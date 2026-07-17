use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea, Sense, UiBuilder};

use crate::model::{Entry, MediaKind, Status};
use crate::storage::Paths;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{self, BtnKind};

#[derive(Debug, Clone)]
pub enum DetailAction {
    Back,
    Delete,
    Duplicate,
    Changed,
    PickCoverFile,
    OpenCoverUrl,
    ClearCover,
    AddField,
    RemoveField(usize),
    OpenApiSearch,
}

pub fn show(
    ui: &mut egui::Ui,
    entry: &mut Entry,
    paths: &Paths,
    ignore_zeros: bool,
) -> Option<DetailAction> {
    let mut action = None;
    let mut changed = false;

    ui.horizontal(|ui| {
        if widgets::text_btn(ui, "←  Назад", BtnKind::Ghost).clicked() {
            action = Some(DetailAction::Back);
        }
        ui.add_space(12.0);
        let score = entry.overall(ignore_zeros);
        ui.label(
            RichText::new(entry.overall_display(ignore_zeros))
                .size(22.0)
                .color(theme::score_color(score))
                .extra_letter_spacing(0.5),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::text_btn(ui, "Удалить", BtnKind::Danger).clicked() {
                action = Some(DetailAction::Delete);
            }
            if widgets::text_btn(ui, "Дублировать", BtnKind::Ghost).clicked() {
                action = Some(DetailAction::Duplicate);
            }
            if widgets::text_btn(ui, "Найти", BtnKind::Accent)
                .on_hover_text("Поиск обложки и данных")
                .clicked()
            {
                action = Some(DetailAction::OpenApiSearch);
            }
        });
    });
    ui.add_space(6.0);
    widgets::hairline(ui);
    ui.add_space(10.0);

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    cover_block(ui, entry, paths, &mut action);
                });

                ui.add_space(20.0);

                ui.vertical(|ui| {
                    ui.set_min_width(ui.available_width().min(520.0).max(280.0));

                    widgets::field_label(ui, "Название");
                    if widgets::flat_edit_single(ui, &mut entry.title, f32::INFINITY, "Без названия")
                        .changed()
                    {
                        changed = true;
                    }

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            widgets::field_label(ui, "Год");
                            let mut year_str =
                                entry.year.map(|y| y.to_string()).unwrap_or_default();
                            if widgets::flat_edit_single(ui, &mut year_str, 72.0, "гггг").changed()
                            {
                                entry.year = year_str.trim().parse().ok();
                                changed = true;
                            }
                        });
                        ui.add_space(14.0);
                        ui.vertical(|ui| {
                            widgets::field_label(ui, "Статус");
                            let mut st = entry.status;
                            // chip row for status
                            ui.horizontal_wrapped(|ui| {
                                for s in Status::ALL {
                                    if widgets::chip(ui, s.label(), st == s).clicked() {
                                        st = s;
                                    }
                                }
                            });
                            if st != entry.status {
                                entry.status = st;
                                changed = true;
                            }
                        });
                    });

                    if entry.kind == MediaKind::Game {
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                widgets::field_label(ui, "Платформа");
                                let platform = entry.platform.get_or_insert_with(String::new);
                                if widgets::flat_edit_single(ui, platform, 140.0, "PC, PS5…")
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                widgets::field_label(ui, "Часы");
                                let mut hours = entry.hours_played.unwrap_or(0.0);
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut hours)
                                            .range(0.0..=10000.0)
                                            .speed(0.5),
                                    )
                                    .changed()
                                {
                                    entry.hours_played = Some(hours);
                                    changed = true;
                                }
                            });
                        });
                    }

                    if entry.kind == MediaKind::Movie {
                        ui.add_space(10.0);
                        widgets::field_label(ui, "Минуты");
                        let mut mins = entry.runtime_min.unwrap_or(0) as i32;
                        if ui
                            .add(egui::DragValue::new(&mut mins).range(0..=600))
                            .changed()
                        {
                            entry.runtime_min = if mins > 0 { Some(mins as u16) } else { None };
                            changed = true;
                        }
                    }

                    ui.add_space(10.0);
                    if widgets::quiet_check(ui, &mut entry.favorite, "Избранное").changed() {
                        changed = true;
                    }
                });
            });

            ui.add_space(20.0);
            widgets::section_label(ui, "Критерии");

            let mut remove_idx = None;
            for (i, field) in entry.fields.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(150.0, 22.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(
                                RichText::new(&field.name)
                                    .size(13.0)
                                    .color(Palette::text_dim()),
                            );
                        },
                    );
                    if ui
                        .add(
                            egui::Slider::new(&mut field.value, 0.0..=10.0)
                                .step_by(0.5)
                                .show_value(true)
                                .clamping(egui::SliderClamping::Always),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if !field.is_builtin
                        && widgets::icon_btn(ui, "×")
                            .on_hover_text("Удалить критерий")
                            .clicked()
                    {
                        remove_idx = Some(i);
                    }
                });
                ui.add_space(2.0);
            }

            if let Some(i) = remove_idx {
                action = Some(DetailAction::RemoveField(i));
            }

            ui.add_space(6.0);
            if widgets::text_btn(ui, "+  Добавить критерий", BtnKind::Accent).clicked() {
                action = Some(DetailAction::AddField);
            }

            ui.add_space(18.0);
            widgets::field_label(ui, "Описание");
            if widgets::flat_edit_multi(ui, &mut entry.description, 5, "Краткое описание…")
                .changed()
            {
                changed = true;
            }

            ui.add_space(10.0);
            widgets::field_label(ui, "Заметки");
            if widgets::flat_edit_multi(ui, &mut entry.notes, 3, "Личные заметки…").changed() {
                changed = true;
            }

            ui.add_space(10.0);
            widgets::field_label(ui, "Теги");
            let mut tags_str = entry.tags.join(", ");
            if widgets::flat_edit_single(ui, &mut tags_str, f32::INFINITY, "sci-fi, шедевр…")
                .changed()
            {
                entry.tags = tags_str
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                changed = true;
            }
            ui.add_space(24.0);
        });

    if changed {
        entry.touch();
        if action.is_none() {
            action = Some(DetailAction::Changed);
        }
    }

    action
}

fn cover_block(
    ui: &mut egui::Ui,
    entry: &Entry,
    paths: &Paths,
    action: &mut Option<DetailAction>,
) {
    let size = egui::vec2(168.0, 252.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 0.0, Palette::placeholder());
    if entry.cover.local_relpath.is_none() {
        ui.painter().rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(1.0, Palette::line()),
            egui::StrokeKind::Inside,
        );
    }

    if let Some(rel) = entry.cover.local_relpath.as_ref() {
        let abs = paths.cover_abs(rel);
        if abs.exists() {
            let uri = format!("file://{}", abs.display());
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect)
                    .layout(Layout::top_down(Align::Center)),
            );
            child.add(
                egui::Image::new(uri)
                    .fit_to_exact_size(size)
                    .corner_radius(0.0)
                    .sense(Sense::hover()),
            );
        }
    } else {
        let galley = ui.painter().layout_no_wrap(
            "нет обложки".into(),
            FontId::proportional(12.0),
            Palette::muted_dim(),
        );
        let pos = rect.center() - galley.size() * 0.5;
        ui.painter().galley(pos, galley, Palette::muted_dim());
    }

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if widgets::text_btn(ui, "Файл", BtnKind::Ghost).clicked() {
            *action = Some(DetailAction::PickCoverFile);
        }
        if widgets::text_btn(ui, "URL", BtnKind::Ghost).clicked() {
            *action = Some(DetailAction::OpenCoverUrl);
        }
        if widgets::text_btn(ui, "API", BtnKind::Accent)
            .on_hover_text("Найти обложку и данные")
            .clicked()
        {
            *action = Some(DetailAction::OpenApiSearch);
        }
        if entry.cover.local_relpath.is_some()
            && widgets::text_btn(ui, "Сброс", BtnKind::Ghost).clicked()
        {
            *action = Some(DetailAction::ClearCover);
        }
    });
}
