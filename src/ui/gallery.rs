use eframe::egui::{self, RichText};
use uuid::Uuid;

use crate::model::{Entry, Library, MediaKind};
use crate::storage::Paths;
use crate::ui::card;
use crate::ui::theme::Palette;
use crate::ui::widgets::{self, BtnKind};
use crate::ui::{FilterState, SortBy};

pub enum GalleryAction {
    Open(Uuid),
    Add,
}

pub fn show(
    ui: &mut egui::Ui,
    library: &Library,
    paths: &Paths,
    kind: MediaKind,
    search: &str,
    filters: &FilterState,
    ignore_zeros: bool,
) -> Option<GalleryAction> {
    let mut action = None;

    let mut items: Vec<&Entry> = library
        .entries_of(kind)
        .filter(|e| matches_search(e, search))
        .filter(|e| matches_filters(e, filters, ignore_zeros))
        .collect();

    sort_entries(&mut items, filters, ignore_zeros);

    let count = items.len();

    if count == 0 && search.trim().is_empty() && filters_are_default(filters) {
        ui.vertical_centered(|ui| {
            ui.add_space(100.0);
            ui.label(
                RichText::new("Полка пуста")
                    .size(15.0)
                    .color(Palette::muted())
                    .extra_letter_spacing(0.4),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Добавь первую запись — и коллекция оживёт")
                    .size(12.5)
                    .color(Palette::muted_dim()),
            );
            ui.add_space(20.0);
            if widgets::text_btn(ui, "＋  Добавить", BtnKind::Accent).clicked() {
                action = Some(GalleryAction::Add);
            }
        });
        return action;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(4.0);
            let avail = ui.available_width();
            let card_w = card::preferred_size().x;
            let gap = 16.0;
            let cols = ((avail + gap) / (card_w + gap)).floor().max(1.0) as usize;

            // Include add card as first cell
            let total_cells = count + 1;
            let rows = total_cells.div_ceil(cols);

            for row in 0..rows {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for col in 0..cols {
                        let idx = row * cols + col;
                        if idx == 0 {
                            if card::show_add_card(ui) {
                                action = Some(GalleryAction::Add);
                            }
                        } else {
                            let item_i = idx - 1;
                            if item_i < items.len() {
                                let e = items[item_i];
                                if card::show(ui, e, paths, ignore_zeros) {
                                    action = Some(GalleryAction::Open(e.id));
                                }
                            }
                        }
                    }
                });
                ui.add_space(gap);
            }

            if count == 0 {
                ui.add_space(24.0);
                ui.label(
                    RichText::new("Ничего не найдено")
                        .color(Palette::muted_dim())
                        .size(12.5),
                );
            }
        });

    action
}

fn matches_search(e: &Entry, search: &str) -> bool {
    let q = search.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    e.title.to_lowercase().contains(&q)
        || e.description.to_lowercase().contains(&q)
        || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
}

fn matches_filters(e: &Entry, f: &FilterState, ignore_zeros: bool) -> bool {
    if !f.statuses.is_empty() && !f.statuses.contains(&e.status) {
        return false;
    }
    if let Some(score) = e.overall(ignore_zeros) {
        if score < f.score_min || score > f.score_max {
            return false;
        }
    } else {
        // unscored: only show if range includes 0 or full range
        if f.score_min > 0.0 {
            return false;
        }
    }
    if let Ok(ymin) = f.year_min.trim().parse::<u16>() {
        match e.year {
            Some(y) if y < ymin => return false,
            None => return false,
            _ => {}
        }
    }
    if let Ok(ymax) = f.year_max.trim().parse::<u16>() {
        match e.year {
            Some(y) if y > ymax => return false,
            None => return false,
            _ => {}
        }
    }
    true
}

fn sort_entries(items: &mut [&Entry], f: &FilterState, ignore_zeros: bool) {
    items.sort_by(|a, b| {
        let ord = match f.sort_by {
            SortBy::Title => a
                .display_title()
                .to_lowercase()
                .cmp(&b.display_title().to_lowercase()),
            SortBy::Year => a.year.cmp(&b.year),
            SortBy::Score => {
                let sa = a.overall(ignore_zeros).unwrap_or(-1.0);
                let sb = b.overall(ignore_zeros).unwrap_or(-1.0);
                sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
            }
            SortBy::Updated => a.updated_at.cmp(&b.updated_at),
        };
        if f.sort_desc {
            ord.reverse()
        } else {
            ord
        }
    });
}

fn filters_are_default(f: &FilterState) -> bool {
    f.statuses.len() == crate::model::Status::ALL.len()
        && f.score_min <= 0.0
        && f.score_max >= 10.0
        && f.year_min.trim().is_empty()
        && f.year_max.trim().is_empty()
}
