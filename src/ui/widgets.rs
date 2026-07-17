//! Laconic controls: text + subtle fill only. No outlines.

use eframe::egui::{
    self, Align, Color32, CursorIcon, FontId, Id, Pos2, Rect, Response, RichText, Sense, Stroke,
    Ui, Vec2,
};

use crate::ui::theme::Palette;

#[derive(Clone, Copy)]
pub enum BtnKind {
    Ghost,
    Accent,
    Danger,
}

/// Plain text control — no box, no underline.
pub fn text_btn(ui: &mut Ui, label: impl Into<String>, kind: BtnKind) -> Response {
    let label = label.into();
    let pad = Vec2::new(6.0, 4.0);
    let font = FontId::proportional(13.0);

    let (base, hover) = match kind {
        BtnKind::Ghost => (Palette::muted(), Palette::text()),
        BtnKind::Accent => (Palette::accent(), Palette::accent_hi()),
        BtnKind::Danger => (Palette::danger(), Palette::danger_hi()),
    };

    let galley = ui
        .painter()
        .layout_no_wrap(label.clone(), font.clone(), base);
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let color = if response.hovered() || response.is_pointer_button_down_on() {
        hover
    } else {
        base
    };
    let galley = ui.painter().layout_no_wrap(label, font, color);
    let text_pos = Pos2::new(
        rect.min.x + pad.x,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, color);

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

pub fn icon_btn(ui: &mut Ui, glyph: &str) -> Response {
    let size = Vec2::splat(26.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let color = if response.hovered() {
        Palette::text()
    } else {
        Palette::muted()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(glyph.to_string(), FontId::proportional(14.0), color);
    let pos = rect.center() - galley.size() * 0.5;
    ui.painter().galley(pos, galley, color);
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Nav tab: selected = brighter text + thin accent mark.
pub fn nav_tab(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let pad = Vec2::new(8.0, 6.0);
    let font = FontId::proportional(13.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Palette::muted());
    let size = Vec2::new(galley.size().x + pad.x * 2.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let color = if selected {
        Palette::text()
    } else if response.hovered() {
        Palette::text_dim()
    } else {
        Palette::muted()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, color);
    let pos = Pos2::new(
        rect.center().x - galley.size().x * 0.5,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(pos, galley, color);

    if selected {
        let y = rect.max.y;
        ui.painter().line_segment(
            [
                Pos2::new(rect.min.x + pad.x, y),
                Pos2::new(rect.max.x - pad.x, y),
            ],
            Stroke::new(1.0, Palette::accent()),
        );
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Filter option — no border. Selected: accent text only.
pub fn chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let pad = Vec2::new(4.0, 4.0);
    let font = FontId::proportional(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Palette::muted());
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let text_c = if selected {
        Palette::accent()
    } else if response.hovered() {
        Palette::text()
    } else {
        Palette::muted()
    };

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

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.add_space(2.0);
    ui.label(
        RichText::new(text)
            .size(11.0)
            .color(Palette::muted_dim()),
    );
    ui.add_space(4.0);
}

/// Barely-there divider.
pub fn hairline(ui: &mut Ui) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 10.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment(
        [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
        Stroke::new(1.0, Palette::line().gamma_multiply(0.7)),
    );
}

/// Search: fill only, no stroke.
pub fn search_field(ui: &mut Ui, text: &mut String, width: f32) -> Response {
    let h = 28.0;
    let (rect, _response) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());

    ui.painter()
        .rect_filled(rect, 0.0, Palette::surface_lo());

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("search_inner")
            .max_rect(rect.shrink2(Vec2::new(10.0, 4.0)))
            .layout(egui::Layout::left_to_right(Align::Center)),
    );
    child.spacing_mut().item_spacing.x = 6.0;
    child.label(RichText::new("⌕").size(12.0).color(Palette::muted_dim()));
    child.add(
        egui::TextEdit::singleline(text)
            .frame(egui::Frame::NONE)
            .desired_width(width - 34.0)
            .text_color(Palette::text())
            .hint_text(RichText::new("Поиск").color(Palette::muted_dim())),
    )
}

pub fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Palette::panel())
        .stroke(Stroke::NONE)
        .corner_radius(0.0)
        .inner_margin(egui::Margin::same(18))
}

pub fn field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.0).color(Palette::muted_dim()));
    ui.add_space(3.0);
}

pub fn flat_edit_single(ui: &mut Ui, text: &mut String, width: f32, hint: &str) -> Response {
    egui::Frame::new()
        .fill(Palette::surface_lo())
        .stroke(Stroke::NONE)
        .corner_radius(0.0)
        .inner_margin(egui::Margin::symmetric(10, 6))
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

pub fn flat_edit_multi(ui: &mut Ui, text: &mut String, rows: usize, hint: &str) -> Response {
    egui::Frame::new()
        .fill(Palette::surface_lo())
        .stroke(Stroke::NONE)
        .corner_radius(0.0)
        .inner_margin(egui::Margin::symmetric(10, 8))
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

/// Toggle: text only. On = accent, off = muted.
pub fn quiet_check(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let id = Id::new(("qcheck", label));
    let prefix = if *on { "●  " } else { "○  " };
    let full = format!("{prefix}{label}");
    let font = FontId::proportional(12.5);
    let color = if *on {
        Palette::accent()
    } else {
        Palette::muted()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(full.clone(), font.clone(), color);
    let pad = Vec2::new(2.0, 4.0);
    let size = galley.size() + pad * 2.0;
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let color = if *on {
        if response.hovered() {
            Palette::accent_hi()
        } else {
            Palette::accent()
        }
    } else if response.hovered() {
        Palette::text_dim()
    } else {
        Palette::muted()
    };
    let galley = ui.painter().layout_no_wrap(full, font, color);
    let pos = Pos2::new(
        rect.min.x + pad.x,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(pos, galley, color);
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let _ = id;
    response
}
