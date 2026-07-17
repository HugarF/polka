use eframe::egui::{self, RichText};

use crate::model::Status;
use crate::ui::theme::Palette;
use crate::ui::{FilterState, SortBy};

pub fn show(ui: &mut egui::Ui, filters: &mut FilterState) {
    ui.vertical(|ui| {
        ui.label(RichText::new("Фильтры").strong().color(Palette::MUTED).small());
        ui.add_space(8.0);

        ui.label(RichText::new("Статус").color(Palette::MUTED).small());
        for s in Status::ALL {
            let mut on = filters.status_enabled(s);
            if ui
                .checkbox(&mut on, RichText::new(s.label()).color(Palette::TEXT))
                .changed()
            {
                filters.toggle_status(s);
            }
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        ui.label(RichText::new("Оценка").color(Palette::MUTED).small());
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut filters.score_min)
                    .range(0.0..=10.0)
                    .speed(0.1)
                    .prefix("от "),
            );
            ui.add(
                egui::DragValue::new(&mut filters.score_max)
                    .range(0.0..=10.0)
                    .speed(0.1)
                    .prefix("до "),
            );
        });
        if filters.score_min > filters.score_max {
            std::mem::swap(&mut filters.score_min, &mut filters.score_max);
        }

        ui.add_space(12.0);
        ui.label(RichText::new("Год").color(Palette::MUTED).small());
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut filters.year_min)
                    .hint_text("от")
                    .desired_width(56.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut filters.year_max)
                    .hint_text("до")
                    .desired_width(56.0),
            );
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        ui.label(RichText::new("Сортировка").color(Palette::MUTED).small());
        egui::ComboBox::from_id_salt("sort_by")
            .selected_text(filters.sort_by.label())
            .show_ui(ui, |ui| {
                for s in SortBy::ALL {
                    ui.selectable_value(&mut filters.sort_by, s, s.label());
                }
            });
        ui.checkbox(
            &mut filters.sort_desc,
            RichText::new("По убыванию").color(Palette::TEXT),
        );

        ui.add_space(16.0);
        if ui
            .add(egui::Button::new(RichText::new("Сбросить").color(Palette::MUTED)).frame(false))
            .clicked()
        {
            *filters = FilterState::default();
        }
    });
}
