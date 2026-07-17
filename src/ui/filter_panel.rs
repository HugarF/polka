use eframe::egui::{self, RichText};

use crate::model::Status;
use crate::ui::theme::Palette;
use crate::ui::widgets::{self, BtnKind};
use crate::ui::{FilterState, SortBy};

pub fn show(ui: &mut egui::Ui, filters: &mut FilterState) {
    ui.add_space(4.0);
    ui.vertical(|ui| {
        widgets::section_label(ui, "Статус");
        for s in Status::ALL {
            let on = filters.status_enabled(s);
            if widgets::chip(ui, s.label(), on).clicked() {
                filters.toggle_status(s);
            }
            ui.add_space(4.0);
        }

        widgets::hairline(ui);
        ui.add_space(4.0);
        widgets::section_label(ui, "Оценка");

        ui.horizontal(|ui| {
            ui.label(RichText::new("от").size(12.0).color(Palette::muted()));
            ui.add(
                egui::DragValue::new(&mut filters.score_min)
                    .range(0.0..=10.0)
                    .speed(0.1)
                    .custom_formatter(|n, _| format!("{n:.1}"))
                    .custom_parser(|s| s.parse().ok()),
            );
            ui.label(RichText::new("до").size(12.0).color(Palette::muted()));
            ui.add(
                egui::DragValue::new(&mut filters.score_max)
                    .range(0.0..=10.0)
                    .speed(0.1)
                    .custom_formatter(|n, _| format!("{n:.1}"))
                    .custom_parser(|s| s.parse().ok()),
            );
        });
        if filters.score_min > filters.score_max {
            std::mem::swap(&mut filters.score_min, &mut filters.score_max);
        }

        ui.add_space(10.0);
        widgets::section_label(ui, "Год");
        ui.horizontal(|ui| {
            widgets::flat_edit_single(ui, &mut filters.year_min, 52.0, "от");
            ui.add_space(4.0);
            widgets::flat_edit_single(ui, &mut filters.year_max, 52.0, "до");
        });

        widgets::hairline(ui);
        ui.add_space(4.0);
        widgets::section_label(ui, "Сортировка");

        // Quiet sort options as chips
        for s in SortBy::ALL {
            let sel = filters.sort_by == s;
            if widgets::chip(ui, s.label(), sel).clicked() {
                filters.sort_by = s;
            }
            ui.add_space(4.0);
        }
        ui.add_space(6.0);
        widgets::quiet_check(ui, &mut filters.sort_desc, "По убыванию");

        ui.add_space(18.0);
        if widgets::text_btn(ui, "Сбросить", BtnKind::Ghost).clicked() {
            *filters = FilterState::default();
        }
    });
}
