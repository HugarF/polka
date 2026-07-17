use eframe::egui::{self, Align, Color32, FontId, Layout, Pos2, Rect, Sense, UiBuilder, Vec2};

use crate::model::Entry;
use crate::storage::Paths;
use crate::ui::theme::{self, Palette};

const CARD_W: f32 = 152.0;
const CARD_H: f32 = 248.0;
const COVER_H: f32 = 200.0;

pub fn preferred_size() -> Vec2 {
    Vec2::new(CARD_W, CARD_H)
}

/// Returns true if clicked.
pub fn show(ui: &mut egui::Ui, entry: &Entry, paths: &Paths, ignore_zeros: bool) -> bool {
    let size = preferred_size();
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    // No hard border at rest — only soft surface + hover line
    ui.painter().rect_filled(rect, 0.0, Palette::panel());
    if response.hovered() {
        ui.painter().rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(1.0, Palette::line_hi()),
            egui::StrokeKind::Inside,
        );
        ui.ctx()
            .set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let cover_draw = Rect::from_min_max(
        rect.min,
        Pos2::new(rect.max.x, rect.min.y + COVER_H),
    );
    paint_cover(ui, cover_draw, entry, paths);

    // Fade line under cover
    ui.painter().line_segment(
        [
            Pos2::new(rect.min.x + 8.0, rect.min.y + COVER_H),
            Pos2::new(rect.max.x - 8.0, rect.min.y + COVER_H),
        ],
        egui::Stroke::new(1.0, Palette::line()),
    );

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
        FontId::proportional(13.0),
        theme::score_color(score),
    );
    let score_pos = Pos2::new(
        footer.max.x - pad - score_galley.size().x,
        footer.min.y + (footer.height() - score_galley.size().y) * 0.5,
    );
    let title_max_w = (score_pos.x - footer.min.x - pad - 8.0).max(20.0);
    let title_galley = painter.layout(
        title.to_string(),
        FontId::proportional(12.5),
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
        FontId::proportional(36.0),
        Color32::from_rgb(0x3a, 0x3a, 0x3e),
    );
    let pos = rect.center() - galley.size() * 0.5;
    ui.painter().galley(pos, galley, Palette::muted_dim());
}

pub fn show_add_card(ui: &mut egui::Ui) -> bool {
    let size = preferred_size();
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let stroke = if response.hovered() {
        egui::Stroke::new(1.0, Palette::accent().gamma_multiply(0.5))
    } else {
        egui::Stroke::new(1.0, Palette::line())
    };
    // Dashed feel via transparent fill
    ui.painter()
        .rect_filled(rect, 0.0, Palette::surface_lo());
    ui.painter()
        .rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);

    let plus_color = if response.hovered() {
        Palette::accent()
    } else {
        Palette::muted_dim()
    };
    let galley = ui.painter().layout_no_wrap(
        "+".into(),
        FontId::proportional(28.0),
        plus_color,
    );
    let pos = rect.center() - galley.size() * 0.5 - Vec2::new(0.0, 8.0);
    ui.painter().galley(pos, galley.clone(), plus_color);

    let label = ui.painter().layout_no_wrap(
        "Добавить".into(),
        FontId::proportional(12.0),
        if response.hovered() {
            Palette::muted()
        } else {
            Palette::muted_dim()
        },
    );
    let lpos = Pos2::new(
        rect.center().x - label.size().x * 0.5,
        pos.y + galley.size().y + 10.0,
    );
    ui.painter().galley(lpos, label, Palette::muted_dim());

    if response.hovered() {
        ui.ctx()
            .set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clone().on_hover_text("Новая запись");
    response.clicked()
}
