use eframe::egui::{self, Align, Color32, FontId, Layout, Pos2, Rect, Sense, UiBuilder, Vec2};

use crate::model::Entry;
use crate::storage::Paths;
use crate::ui::theme::{self, Palette};

const CARD_W: f32 = 152.0;
const CARD_H: f32 = 246.0;
const COVER_H: f32 = 202.0;

pub fn preferred_size() -> Vec2 {
    Vec2::new(CARD_W, CARD_H)
}

pub fn show(ui: &mut egui::Ui, entry: &Entry, paths: &Paths, ignore_zeros: bool) -> bool {
    let size = preferred_size();
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    // No border — only slight lift on hover via fill
    let fill = if response.hovered() {
        Palette::surface()
    } else {
        Palette::panel()
    };
    ui.painter().rect_filled(rect, 0.0, fill);

    if response.hovered() {
        ui.ctx()
            .set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let cover_draw = Rect::from_min_max(
        rect.min,
        Pos2::new(rect.max.x, rect.min.y + COVER_H),
    );
    paint_cover(ui, cover_draw, entry, paths);

    let footer = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + COVER_H),
        rect.max,
    );
    let pad = 10.0;
    let title = entry.display_title();
    let score = entry.overall(ignore_zeros);
    let score_str = entry.overall_display(ignore_zeros);

    let painter = ui.painter().with_clip_rect(footer.shrink(1.0));
    let score_galley = painter.layout_no_wrap(
        score_str,
        FontId::proportional(12.5),
        theme::score_color(score),
    );
    let score_pos = Pos2::new(
        footer.max.x - pad - score_galley.size().x,
        footer.min.y + (footer.height() - score_galley.size().y) * 0.5,
    );
    let title_max_w = (score_pos.x - footer.min.x - pad - 8.0).max(20.0);
    let title_galley = painter.layout(
        title.to_string(),
        FontId::proportional(12.0),
        Palette::text_dim(),
        title_max_w,
    );
    let title_pos = Pos2::new(
        footer.min.x + pad,
        footer.center().y - title_galley.size().y * 0.5,
    );
    painter.galley(title_pos, title_galley, Palette::text_dim());
    painter.galley(score_pos, score_galley, theme::score_color(score));

    if response.hovered() {
        response.clone().on_hover_text(entry.display_title());
    }

    response.clicked()
}

fn paint_cover(ui: &mut egui::Ui, rect: Rect, entry: &Entry, paths: &Paths) {
    ui.painter()
        .rect_filled(rect, 0.0, Palette::placeholder());

    if let Some(rel) = entry.cover.local_relpath.as_ref() {
        let abs = paths.cover_abs(rel);
        if abs.exists() {
            let uri = format!("file://{}", abs.display());
            let img = egui::Image::new(uri)
                .fit_to_exact_size(rect.size())
                .sense(Sense::hover());
            let mut child_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect)
                    .layout(Layout::top_down(Align::Center)),
            );
            child_ui.add(img);
            return;
        }
    }

    let letter = entry
        .display_title()
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "·".into());
    let galley = ui.painter().layout_no_wrap(
        letter,
        FontId::proportional(32.0),
        Color32::from_rgb(0x32, 0x32, 0x36),
    );
    let pos = rect.center() - galley.size() * 0.5;
    ui.painter().galley(pos, galley, Palette::muted_dim());
}

pub fn show_add_card(ui: &mut egui::Ui) -> bool {
    let size = preferred_size();
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let fill = if response.hovered() {
        Palette::surface()
    } else {
        Palette::surface_lo()
    };
    ui.painter().rect_filled(rect, 0.0, fill);

    let plus_color = if response.hovered() {
        Palette::accent()
    } else {
        Palette::muted_dim()
    };
    let galley = ui
        .painter()
        .layout_no_wrap("+".into(), FontId::proportional(26.0), plus_color);
    let pos = rect.center() - galley.size() * 0.5 - Vec2::new(0.0, 10.0);
    ui.painter().galley(pos, galley.clone(), plus_color);

    let label_c = if response.hovered() {
        Palette::muted()
    } else {
        Palette::muted_dim()
    };
    let label = ui
        .painter()
        .layout_no_wrap("Добавить".into(), FontId::proportional(12.0), label_c);
    let lpos = Pos2::new(
        rect.center().x - label.size().x * 0.5,
        pos.y + galley.size().y + 10.0,
    );
    ui.painter().galley(lpos, label, label_c);

    if response.hovered() {
        ui.ctx()
            .set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clone().on_hover_text("Новая запись");
    response.clicked()
}
