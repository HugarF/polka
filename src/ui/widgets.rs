//! Custom lightweight controls — no stock egui button chrome.

use eframe::egui::{
    self, Align, Color32, CursorIcon, FontId, Id, Pos2, Rect, Response, RichText, Sense, Stroke,
    Ui, Vec2,
};

use crate::ui::theme::Palette;

#[derive(Clone, Copy)]
pub enum BtnKind {
    /// Quiet text, muted → text on hover
    Ghost,
    /// Accent text (primary action)
    Accent,
    /// Danger text
    Danger,
    /// Subtle filled pill (rare)
    Soft,
}

/// Frameless text control — looks like a label, acts like a button.
pub fn text_btn(ui: &mut Ui, label: impl Into<String>, kind: BtnKind) -> Response {
    let label = label.into();
    let pad = Vec2::new(8.0, 5.0);
    let font = FontId::proportional(13.5);

    let (base, hover, active) = match kind {
        BtnKind::Ghost => (Palette::muted(), Palette::text(), Palette::text()),
        BtnKind::Accent => (Palette::accent(), Palette::accent_hi(), Palette::accent_hi()),
        BtnKind::Danger => (Palette::danger(), Palette::danger_hi(), Palette::danger_hi()),
        BtnKind::Soft => (Palette::text(), Palette::text(), Palette::text()),
    };

    let galley = ui.painter().layout_no_wrap(label, font, base);
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let color = if response.is_pointer_button_down_on() {
        active
    } else if response.hovered() {
        hover
    } else {
        base
    };

    if matches!(kind, BtnKind::Soft) {
        let fill = if response.hovered() {
            Palette::surface_hi()
        } else {
            Palette::surface()
        };
        ui.painter()
            .rect_filled(rect, 0.0, fill);
    }

    let text_pos = Pos2::new(
        rect.min.x + pad.x,
        rect.center().y - galley.size().y * 0.5,
    );
    // re-layout with final color
    let galley = ui.painter().layout_no_wrap(
        galley.text().to_string(),
        FontId::proportional(13.5),
        color,
    );
    ui.painter().galley(text_pos, galley, color);

    // Hairline underline on hover for ghost/accent
    if response.hovered() && !matches!(kind, BtnKind::Soft) {
        let y = rect.max.y - 2.0;
        ui.painter().line_segment(
            [
                Pos2::new(rect.min.x + pad.x, y),
                Pos2::new(rect.max.x - pad.x, y),
            ],
            Stroke::new(1.0, color.gamma_multiply(0.55)),
        );
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Compact icon-sized square (settings, close, etc.)
pub fn icon_btn(ui: &mut Ui, glyph: &str) -> Response {
    let size = Vec2::splat(28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let color = if response.hovered() {
        Palette::text()
    } else {
        Palette::muted()
    };
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, Palette::surface());
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let galley = ui
        .painter()
        .layout_no_wrap(glyph.to_string(), FontId::proportional(14.0), color);
    let pos = rect.center() - galley.size() * 0.5;
    ui.painter().galley(pos, galley, color);
    response
}

/// Top-level nav tab with accent underline when selected.
pub fn nav_tab(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let pad = Vec2::new(10.0, 8.0);
    let font = FontId::proportional(if selected { 14.0 } else { 13.5 });
    let color = if selected {
        Palette::text()
    } else {
        Palette::muted()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), color);
    let size = Vec2::new(galley.size().x + pad.x * 2.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let color = if response.hovered() && !selected {
        Palette::text_dim()
    } else if selected {
        Palette::text()
    } else {
        Palette::muted()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, color);
    let pos = Pos2::new(
        rect.center().x - galley.size().x * 0.5,
        rect.center().y - galley.size().y * 0.5 - 1.0,
    );
    ui.painter().galley(pos, galley, color);

    if selected {
        let y = rect.max.y - 1.0;
        ui.painter().line_segment(
            [
                Pos2::new(rect.min.x + 6.0, y),
                Pos2::new(rect.max.x - 6.0, y),
            ],
            Stroke::new(1.5, Palette::accent()),
        );
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Toggle chip for filters — selected = soft fill + accent text.
pub fn chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let pad = Vec2::new(10.0, 5.0);
    let font = FontId::proportional(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Palette::text());
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let (fill, text_c, stroke) = if selected {
        (
            Palette::accent_soft(),
            Palette::accent(),
            Stroke::new(1.0, Palette::accent().gamma_multiply(0.35)),
        )
    } else if response.hovered() {
        (
            Palette::surface(),
            Palette::text_dim(),
            Stroke::new(1.0, Palette::line()),
        )
    } else {
        (
            Color32::TRANSPARENT,
            Palette::muted(),
            Stroke::new(1.0, Palette::line()),
        )
    };

    ui.painter().rect_filled(rect, 0.0, fill);
    ui.painter()
        .rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);

    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, text_c);
    let pos = rect.center() - galley.size() * 0.5;
    ui.painter().galley(pos, galley, text_c);

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

// chips are sharp rectangles (radius 0)

/// Quiet section heading.
pub fn section_label(ui: &mut Ui, text: &str) {
    ui.add_space(2.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .size(10.5)
            .color(Palette::muted_dim())
            .extra_letter_spacing(1.2),
    );
    ui.add_space(6.0);
}

/// Thin horizontal rule.
pub fn hairline(ui: &mut Ui) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 8.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment(
        [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
        Stroke::new(1.0, Palette::line()),
    );
}

/// Minimal search field — flat fill, no heavy border.
pub fn search_field(ui: &mut Ui, text: &mut String, width: f32) -> Response {
    let h = 30.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());

    let fill = if response.hovered() || response.has_focus() {
        Palette::surface()
    } else {
        Palette::surface_lo()
    };
    ui.painter().rect_filled(rect, 0.0, fill);
    if response.has_focus() || response.hovered() {
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, Palette::line_hi()),
            egui::StrokeKind::Inside,
        );
    }

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("search_inner")
            .max_rect(rect.shrink2(Vec2::new(10.0, 4.0)))
            .layout(egui::Layout::left_to_right(Align::Center)),
    );
    child.spacing_mut().item_spacing.x = 6.0;
    child.label(RichText::new("⌕").size(13.0).color(Palette::muted_dim()));
    let te = child.add(
        egui::TextEdit::singleline(text)
            .frame(egui::Frame::NONE)
            .desired_width(width - 36.0)
            .text_color(Palette::text())
            .hint_text(RichText::new("Поиск").color(Palette::muted_dim())),
    );
    // Prefer text edit response for change detection
    te
}

/// Soft panel frame for dialogs / groups.
pub fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Palette::panel())
        .stroke(Stroke::new(1.0, Palette::line()))
        .corner_radius(0.0)
        .inner_margin(egui::Margin::same(16))
}

/// Field label above inputs.
pub fn field_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(11.5)
            .color(Palette::muted()),
    );
    ui.add_space(3.0);
}

/// Styled text edit — flat background.
pub fn flat_edit_single(ui: &mut Ui, text: &mut String, width: f32, hint: &str) -> Response {
    let frame = egui::Frame::new()
        .fill(Palette::surface_lo())
        .corner_radius(0.0)
        .inner_margin(egui::Margin::symmetric(10, 6));
    frame
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(text)
                    .frame(egui::Frame::NONE)
                    .desired_width(width)
                    .text_color(Palette::text())
                    .hint_text(RichText::new(hint).color(Palette::muted_dim())),
            )
        })
        .inner
}

pub fn flat_edit_multi(
    ui: &mut Ui,
    text: &mut String,
    rows: usize,
    hint: &str,
) -> Response {
    let frame = egui::Frame::new()
        .fill(Palette::surface_lo())
        .corner_radius(0.0)
        .inner_margin(egui::Margin::symmetric(10, 8));
    frame
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(text)
                    .frame(egui::Frame::NONE)
                    .desired_width(f32::INFINITY)
                    .desired_rows(rows)
                    .text_color(Palette::text())
                    .hint_text(RichText::new(hint).color(Palette::muted_dim())),
            )
        })
        .inner
}

/// Quiet checkbox — custom square + label.
pub fn quiet_check(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let id = Id::new(("qcheck", label));
    let pad = 6.0;
    let box_s = 14.0;
    let font = FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Palette::text());
    let size = Vec2::new(box_s + pad + galley.size().x + 4.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    let box_rect = Rect::from_min_size(
        Pos2::new(rect.min.x, rect.center().y - box_s * 0.5),
        Vec2::splat(box_s),
    );
    let stroke = if *on {
        Stroke::new(1.0, Palette::accent())
    } else {
        Stroke::new(1.0, Palette::line_hi())
    };
    ui.painter().rect_filled(
        box_rect,
        0.0,
        if *on {
            Palette::accent_soft()
        } else {
            Color32::TRANSPARENT
        },
    );
    ui.painter()
        .rect_stroke(box_rect, 0.0, stroke, egui::StrokeKind::Inside);
    if *on {
        // small check mark via lines
        let c = box_rect.center();
        ui.painter().line_segment(
            [c + Vec2::new(-3.0, 0.5), c + Vec2::new(-0.5, 2.5)],
            Stroke::new(1.5, Palette::accent()),
        );
        ui.painter().line_segment(
            [c + Vec2::new(-0.5, 2.5), c + Vec2::new(3.5, -2.5)],
            Stroke::new(1.5, Palette::accent()),
        );
    }

    let text_c = if response.hovered() {
        Palette::text()
    } else {
        Palette::text_dim()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, text_c);
    let tpos = Pos2::new(
        box_rect.max.x + pad,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(tpos, galley, text_c);
    let _ = id;
    response
}
