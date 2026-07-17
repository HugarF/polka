use std::sync::atomic::{AtomicU8, Ordering};

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Theme, Visuals,
};

use crate::model::ColorTheme;

static THEME_ID: AtomicU8 = AtomicU8::new(0);

/// Active color set (runtime, not const — switches with theme).
#[derive(Clone, Copy)]
pub struct Colors {
    pub bg: Color32,
    pub panel: Color32,
    pub surface_lo: Color32,
    pub surface: Color32,
    pub surface_hi: Color32,
    pub line: Color32,
    pub line_hi: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub muted: Color32,
    pub muted_dim: Color32,
    pub accent: Color32,
    pub accent_hi: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub danger_hi: Color32,
    pub placeholder: Color32,
}

pub fn set_theme_id(t: ColorTheme) {
    THEME_ID.store(t as u8, Ordering::Relaxed);
}

pub fn current_theme() -> ColorTheme {
    match THEME_ID.load(Ordering::Relaxed) {
        1 => ColorTheme::Slate,
        2 => ColorTheme::Frost,
        3 => ColorTheme::Noir,
        _ => ColorTheme::Graphite,
    }
}

#[inline]
pub fn colors() -> Colors {
    theme_colors(current_theme())
}

/// Namespace for `Palette::bg()` style accessors (live theme).
pub struct Palette;

impl Palette {
    #[inline] pub fn bg() -> Color32 { colors().bg }
    #[inline] pub fn panel() -> Color32 { colors().panel }
    #[inline] pub fn surface_lo() -> Color32 { colors().surface_lo }
    #[inline] pub fn surface() -> Color32 { colors().surface }
    #[inline] pub fn surface_hi() -> Color32 { colors().surface_hi }
    #[inline] pub fn line() -> Color32 { colors().line }
    #[inline] pub fn line_hi() -> Color32 { colors().line_hi }
    #[inline] pub fn text() -> Color32 { colors().text }
    #[inline] pub fn text_dim() -> Color32 { colors().text_dim }
    #[inline] pub fn muted() -> Color32 { colors().muted }
    #[inline] pub fn muted_dim() -> Color32 { colors().muted_dim }
    #[inline] pub fn accent() -> Color32 { colors().accent }
    #[inline] pub fn accent_hi() -> Color32 { colors().accent_hi }
    #[inline] pub fn accent_soft() -> Color32 { colors().accent_soft }
    #[inline] pub fn danger() -> Color32 { colors().danger }
    #[inline] pub fn danger_hi() -> Color32 { colors().danger_hi }
    #[inline] pub fn placeholder() -> Color32 { colors().placeholder }
}

pub fn theme_colors(t: ColorTheme) -> Colors {
    match t {
        // Default: cool graphite, steel accent — no yellow
        ColorTheme::Graphite => Colors {
            bg: Color32::from_rgb(0x0a, 0x0a, 0x0b),
            panel: Color32::from_rgb(0x10, 0x10, 0x12),
            surface_lo: Color32::from_rgb(0x14, 0x14, 0x16),
            surface: Color32::from_rgb(0x1a, 0x1a, 0x1d),
            surface_hi: Color32::from_rgb(0x22, 0x22, 0x26),
            line: Color32::from_rgb(0x2a, 0x2a, 0x2e),
            line_hi: Color32::from_rgb(0x3c, 0x3c, 0x42),
            text: Color32::from_rgb(0xee, 0xee, 0xf0),
            text_dim: Color32::from_rgb(0xb0, 0xb0, 0xb4),
            muted: Color32::from_rgb(0x78, 0x78, 0x7e),
            muted_dim: Color32::from_rgb(0x4e, 0x4e, 0x54),
            accent: Color32::from_rgb(0xa8, 0xb0, 0xbc),
            accent_hi: Color32::from_rgb(0xc4, 0xca, 0xd4),
            accent_soft: Color32::from_rgb(0x1e, 0x20, 0x24),
            danger: Color32::from_rgb(0xb0, 0x6a, 0x6a),
            danger_hi: Color32::from_rgb(0xc8, 0x80, 0x80),
            placeholder: Color32::from_rgb(0x16, 0x16, 0x18),
        },
        ColorTheme::Slate => Colors {
            bg: Color32::from_rgb(0x0b, 0x0d, 0x10),
            panel: Color32::from_rgb(0x11, 0x14, 0x18),
            surface_lo: Color32::from_rgb(0x15, 0x18, 0x1d),
            surface: Color32::from_rgb(0x1b, 0x20, 0x27),
            surface_hi: Color32::from_rgb(0x24, 0x2b, 0x34),
            line: Color32::from_rgb(0x2a, 0x32, 0x3c),
            line_hi: Color32::from_rgb(0x3a, 0x46, 0x54),
            text: Color32::from_rgb(0xe8, 0xec, 0xf0),
            text_dim: Color32::from_rgb(0xa8, 0xb2, 0xbc),
            muted: Color32::from_rgb(0x70, 0x7c, 0x8a),
            muted_dim: Color32::from_rgb(0x4a, 0x54, 0x60),
            accent: Color32::from_rgb(0x7a, 0x96, 0xae),
            accent_hi: Color32::from_rgb(0x9a, 0xb4, 0xc8),
            accent_soft: Color32::from_rgb(0x18, 0x1e, 0x26),
            danger: Color32::from_rgb(0xb0, 0x6a, 0x6a),
            danger_hi: Color32::from_rgb(0xc8, 0x80, 0x80),
            placeholder: Color32::from_rgb(0x14, 0x18, 0x1c),
        },
        ColorTheme::Frost => Colors {
            bg: Color32::from_rgb(0x0a, 0x0c, 0x0e),
            panel: Color32::from_rgb(0x10, 0x13, 0x16),
            surface_lo: Color32::from_rgb(0x14, 0x18, 0x1c),
            surface: Color32::from_rgb(0x1a, 0x20, 0x26),
            surface_hi: Color32::from_rgb(0x22, 0x2a, 0x32),
            line: Color32::from_rgb(0x2c, 0x36, 0x40),
            line_hi: Color32::from_rgb(0x3e, 0x4c, 0x58),
            text: Color32::from_rgb(0xec, 0xf0, 0xf4),
            text_dim: Color32::from_rgb(0xb0, 0xbc, 0xc6),
            muted: Color32::from_rgb(0x72, 0x82, 0x90),
            muted_dim: Color32::from_rgb(0x4c, 0x58, 0x64),
            accent: Color32::from_rgb(0x8a, 0xb4, 0xc8),
            accent_hi: Color32::from_rgb(0xaa, 0xcc, 0xdc),
            accent_soft: Color32::from_rgb(0x16, 0x1e, 0x24),
            danger: Color32::from_rgb(0xb0, 0x6a, 0x6a),
            danger_hi: Color32::from_rgb(0xc8, 0x80, 0x80),
            placeholder: Color32::from_rgb(0x12, 0x16, 0x1a),
        },
        ColorTheme::Noir => Colors {
            bg: Color32::from_rgb(0x00, 0x00, 0x00),
            panel: Color32::from_rgb(0x0a, 0x0a, 0x0a),
            surface_lo: Color32::from_rgb(0x0e, 0x0e, 0x0e),
            surface: Color32::from_rgb(0x14, 0x14, 0x14),
            surface_hi: Color32::from_rgb(0x1e, 0x1e, 0x1e),
            line: Color32::from_rgb(0x28, 0x28, 0x28),
            line_hi: Color32::from_rgb(0x40, 0x40, 0x40),
            text: Color32::from_rgb(0xf2, 0xf2, 0xf2),
            text_dim: Color32::from_rgb(0xb0, 0xb0, 0xb0),
            muted: Color32::from_rgb(0x70, 0x70, 0x70),
            muted_dim: Color32::from_rgb(0x48, 0x48, 0x48),
            accent: Color32::from_rgb(0xe0, 0xe0, 0xe0),
            accent_hi: Color32::from_rgb(0xff, 0xff, 0xff),
            accent_soft: Color32::from_rgb(0x18, 0x18, 0x18),
            danger: Color32::from_rgb(0xc0, 0x60, 0x60),
            danger_hi: Color32::from_rgb(0xe0, 0x78, 0x78),
            placeholder: Color32::from_rgb(0x0c, 0x0c, 0x0c),
        },
    }
}

/// Apply visuals for `t` immediately (no restart).
pub fn apply(ctx: &egui::Context, t: ColorTheme) {
    set_theme_id(t);
    let p = theme_colors(t);

    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(p.text_dim);
    visuals.window_fill = p.panel;
    visuals.panel_fill = p.bg;
    visuals.extreme_bg_color = p.bg;
    visuals.faint_bg_color = p.surface_lo;
    visuals.code_bg_color = p.surface_lo;

    let flat = |bg: Color32, fg: Color32| egui::style::WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: bg,
        bg_stroke: Stroke::NONE,
        fg_stroke: Stroke::new(1.0, fg),
        corner_radius: CornerRadius::ZERO,
        expansion: 0.0,
    };

    visuals.widgets.noninteractive = flat(p.bg, p.muted);
    visuals.widgets.inactive = flat(Color32::TRANSPARENT, p.text_dim);
    visuals.widgets.hovered = flat(p.surface, p.text);
    visuals.widgets.active = flat(p.surface_hi, p.text);
    visuals.widgets.open = flat(p.surface, p.text);

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, p.accent.gamma_multiply(0.45));
    visuals.hyperlink_color = p.accent;
    visuals.warn_fg_color = p.accent;
    visuals.error_fg_color = p.danger;
    visuals.window_stroke = Stroke::new(1.0, p.line);
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.popup_shadow = egui::Shadow::NONE;
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.striped = false;
    visuals.slider_trailing_fill = true;
    visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.5 };

    ctx.set_visuals_of(Theme::Dark, visuals.clone());
    ctx.set_visuals(visuals);
    ctx.set_theme(Theme::Dark);

    ctx.style_mut_of(Theme::Dark, |style| {
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        style.spacing.window_margin = egui::Margin::same(14);
        style.spacing.indent = 14.0;
        style.spacing.slider_width = 160.0;
        style.interaction.tooltip_delay = 0.4;
        style.visuals.widgets.inactive.expansion = 0.0;

        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(13.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(13.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(16.0, FontFamily::Proportional),
        );
    });
}

pub fn score_color(score: Option<f32>) -> Color32 {
    let p = colors();
    match score {
        Some(s) if s >= 8.0 => p.accent,
        Some(s) if s >= 6.0 => p.text,
        Some(_) => p.text_dim,
        None => p.muted_dim,
    }
}
