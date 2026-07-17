use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea, Sense, UiBuilder};

use crate::model::{Entry, MediaKind, Status};
use crate::storage::Paths;
use crate::ui::theme::{self, Palette};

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
    /// Open TMDB/RAWG search dialog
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
        if ui
            .add(egui::Button::new(RichText::new("← Назад").color(Palette::MUTED)).frame(false))
            .clicked()
        {
            action = Some(DetailAction::Back);
        }
        ui.add_space(8.0);
        let score = entry.overall(ignore_zeros);
        ui.label(
            RichText::new(entry.overall_display(ignore_zeros))
                .strong()
                .size(18.0)
                .color(theme::score_color(score)),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(egui::Button::new(RichText::new("Удалить").color(Palette::DANGER)).frame(false))
                .clicked()
            {
                action = Some(DetailAction::Delete);
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("Дублировать").color(Palette::MUTED))
                        .frame(false),
                )
                .clicked()
            {
                action = Some(DetailAction::Duplicate);
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("🔍 Найти").color(Palette::ACCENT)).frame(false),
                )
                .on_hover_text("Поиск обложки и данных (TMDB / RAWG)")
                .clicked()
            {
                action = Some(DetailAction::OpenApiSearch);
            }
        });
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    cover_block(ui, entry, paths, &mut action);
                });

                ui.add_space(16.0);

                ui.vertical(|ui| {
                    ui.set_min_width(ui.available_width().min(520.0).max(280.0));

                    ui.label(RichText::new("Название").color(Palette::MUTED).small());
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut entry.title)
                                .desired_width(f32::INFINITY)
                                .hint_text("Без названия"),
                        )
                        .changed()
                    {
                        changed = true;
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Год").color(Palette::MUTED).small());
                            let mut year_str =
                                entry.year.map(|y| y.to_string()).unwrap_or_default();
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut year_str)
                                        .desired_width(72.0)
                                        .hint_text("гггг"),
                                )
                                .changed()
                            {
                                entry.year = year_str.trim().parse().ok();
                                changed = true;
                            }
                        });
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Статус").color(Palette::MUTED).small());
                            let mut st = entry.status;
                            egui::ComboBox::from_id_salt("status")
                                .selected_text(st.label())
                                .show_ui(ui, |ui| {
                                    for s in Status::ALL {
                                        ui.selectable_value(&mut st, s, s.label());
                                    }
                                });
                            if st != entry.status {
                                entry.status = st;
                                changed = true;
                            }
                        });

                        if entry.kind == MediaKind::Game {
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Платформа").color(Palette::MUTED).small());
                                let platform = entry.platform.get_or_insert_with(String::new);
                                if ui
                                    .add(
                                        egui::TextEdit::singleline(platform)
                                            .desired_width(120.0)
                                            .hint_text("PC, PS5…"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Часы").color(Palette::MUTED).small());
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
                        }

                        if entry.kind == MediaKind::Movie {
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Минуты").color(Palette::MUTED).small());
                                let mut mins = entry.runtime_min.unwrap_or(0) as i32;
                                if ui
                                    .add(egui::DragValue::new(&mut mins).range(0..=600))
                                    .changed()
                                {
                                    entry.runtime_min =
                                        if mins > 0 { Some(mins as u16) } else { None };
                                    changed = true;
                                }
                            });
                        }
                    });

                    ui.add_space(8.0);
                    if ui.checkbox(&mut entry.favorite, "Избранное").changed() {
                        changed = true;
                    }
                });
            });

            ui.add_space(16.0);
            ui.label(RichText::new("Критерии").strong().color(Palette::MUTED));
            ui.add_space(6.0);

            let mut remove_idx = None;
            for (i, field) in entry.fields.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let label_w = 160.0;
                    ui.allocate_ui_with_layout(
                        egui::vec2(label_w, 20.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(RichText::new(&field.name).color(Palette::TEXT));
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
                        && ui
                            .add(
                                egui::Button::new(RichText::new("✕").small().color(Palette::MUTED))
                                    .frame(false),
                            )
                            .on_hover_text("Удалить критерий")
                            .clicked()
                    {
                        remove_idx = Some(i);
                    }
                });
            }

            if let Some(i) = remove_idx {
                action = Some(DetailAction::RemoveField(i));
            }

            ui.add_space(4.0);
            if ui
                .add(
                    egui::Button::new(RichText::new("+ Добавить критерий").color(Palette::ACCENT))
                        .frame(false),
                )
                .clicked()
            {
                action = Some(DetailAction::AddField);
            }

            ui.add_space(16.0);
            ui.label(RichText::new("Описание").color(Palette::MUTED).small());
            if ui
                .add(
                    egui::TextEdit::multiline(&mut entry.description)
                        .desired_width(f32::INFINITY)
                        .desired_rows(5)
                        .hint_text("Краткое описание…"),
                )
                .changed()
            {
                changed = true;
            }

            ui.add_space(8.0);
            ui.label(RichText::new("Заметки").color(Palette::MUTED).small());
            if ui
                .add(
                    egui::TextEdit::multiline(&mut entry.notes)
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .hint_text("Личные заметки…"),
                )
                .changed()
            {
                changed = true;
            }

            ui.add_space(8.0);
            ui.label(
                RichText::new("Теги (через запятую)")
                    .color(Palette::MUTED)
                    .small(),
            );
            let mut tags_str = entry.tags.join(", ");
            if ui
                .add(
                    egui::TextEdit::singleline(&mut tags_str)
                        .desired_width(f32::INFINITY)
                        .hint_text("sci-fi, шедевр…"),
                )
                .changed()
            {
                entry.tags = tags_str
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                changed = true;
            }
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
    let size = egui::vec2(160.0, 240.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 4.0, Palette::PLACEHOLDER);
    ui.painter().rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0, Palette::STROKE),
        egui::StrokeKind::Inside,
    );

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
                    .sense(Sense::hover()),
            );
        }
    } else {
        let galley = ui.painter().layout_no_wrap(
            "нет обложки".into(),
            FontId::proportional(12.0),
            Palette::MUTED,
        );
        let pos = rect.center() - galley.size() * 0.5;
        ui.painter().galley(pos, galley, Palette::MUTED);
    }

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.small_button("Файл…").clicked() {
            *action = Some(DetailAction::PickCoverFile);
        }
        if ui.small_button("URL…").clicked() {
            *action = Some(DetailAction::OpenCoverUrl);
        }
        if ui
            .small_button("API…")
            .on_hover_text("Найти обложку и данные")
            .clicked()
        {
            *action = Some(DetailAction::OpenApiSearch);
        }
        if entry.cover.local_relpath.is_some() && ui.small_button("✕").clicked() {
            *action = Some(DetailAction::ClearCover);
        }
    });
}
