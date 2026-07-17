use eframe::egui::{self, Color32, CornerRadius, Stroke, Theme, Visuals};

/// Minimal dark palette — one muted accent, no rainbow.
pub struct Palette;

impl Palette {
    pub const BG: Color32 = Color32::from_rgb(0x12, 0x12, 0x12);
    pub const PANEL: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1a);
    pub const PANEL_HOVER: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);
    pub const STROKE: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2a);
    pub const STROKE_FOCUS: Color32 = Color32::from_rgb(0x3a, 0x3a, 0x3a);
    pub const TEXT: Color32 = Color32::from_rgb(0xe0, 0xe0, 0xe0);
    pub const MUTED: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);
    /// Warm muted gold-grey accent
    pub const ACCENT: Color32 = Color32::from_rgb(0xc4, 0xa5, 0x74);
    pub const DANGER: Color32 = Color32::from_rgb(0xb0, 0x60, 0x60);
    pub const PLACEHOLDER: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
}

pub fn apply(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(Palette::TEXT);
    visuals.window_fill = Palette::PANEL;
    visuals.panel_fill = Palette::BG;
    visuals.extreme_bg_color = Palette::BG;
    visuals.faint_bg_color = Palette::PANEL;
    visuals.widgets.noninteractive.bg_fill = Palette::PANEL;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Palette::MUTED);
    visuals.widgets.inactive.bg_fill = Palette::PANEL;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Palette::TEXT);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Palette::STROKE);
    visuals.widgets.hovered.bg_fill = Palette::PANEL_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Palette::STROKE_FOCUS);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Palette::TEXT);
    visuals.widgets.active.bg_fill = Palette::PANEL_HOVER;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, Palette::ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Palette::TEXT);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xc4, 0xa5, 0x74, 40);
    visuals.selection.stroke = Stroke::new(1.0, Palette::ACCENT);
    visuals.hyperlink_color = Palette::ACCENT;
    visuals.warn_fg_color = Palette::ACCENT;
    visuals.error_fg_color = Palette::DANGER;
    visuals.window_stroke = Stroke::new(1.0, Palette::STROKE);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(4);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);
    visuals.widgets.active.corner_radius = CornerRadius::same(4);
    visuals.widgets.open.corner_radius = CornerRadius::same(4);

    ctx.set_visuals_of(Theme::Dark, visuals.clone());
    ctx.set_visuals(visuals);
    ctx.set_theme(Theme::Dark);

    ctx.style_mut_of(Theme::Dark, |style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.window_margin = egui::Margin::same(12);
        style.interaction.tooltip_delay = 0.35;
    });
}

pub fn score_color(score: Option<f32>) -> Color32 {
    match score {
        Some(s) if s >= 8.0 => Palette::ACCENT,
        Some(_) => Palette::TEXT,
        None => Palette::MUTED,
    }
}
