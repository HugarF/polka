use eframe::egui::{self, RichText, ScrollArea};

use crate::api::{self, SearchHit};
use crate::model::{MediaKind, Settings};
use crate::storage::Paths;
use crate::ui::theme::Palette;
use crate::ui::UiFlags;

pub enum DialogResult {
    None,
    SettingsSaved,
    FieldAdded {
        name: String,
        value: f32,
        to_template: bool,
    },
    CoverUrl(String),
    DeleteConfirmed(uuid::Uuid),
    DeleteCancelled,
    /// Run API search with current query (app spawns work)
    ApiSearchRun,
    /// Apply selected hit to current entry
    ApiApply(SearchHit),
}

pub fn show_all(
    ctx: &egui::Context,
    flags: &mut UiFlags,
    settings: &mut Settings,
    paths: &Paths,
    api_kind: Option<MediaKind>,
) -> DialogResult {
    let mut result = DialogResult::None;

    if let Some(banner) = flags.banner.clone() {
        egui::Area::new(egui::Id::new("banner"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 8.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(Palette::PANEL)
                    .stroke(egui::Stroke::new(1.0, Palette::STROKE))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        let color = if banner.is_error {
                            Palette::DANGER
                        } else {
                            Palette::ACCENT
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&banner.text).color(color));
                            if ui.small_button("✕").clicked() {
                                flags.banner = None;
                            }
                        });
                    });
            });
    }

    if flags.show_settings {
        let mut open = true;
        egui::Window::new("Настройки")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label(RichText::new("Данные").color(Palette::MUTED).small());
                ui.label(
                    RichText::new(paths.data_dir.display().to_string())
                        .small()
                        .color(Palette::TEXT),
                );
                if ui.button("Открыть папку").clicked() {
                    let _ = open::that(&paths.data_dir);
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                ui.checkbox(&mut settings.autosave, "Автосохранение");
                ui.checkbox(
                    &mut settings.ignore_zero_scores,
                    "Игнорировать нули в средней оценке",
                );

                ui.add_space(12.0);
                ui.label(RichText::new("API (поиск обложек и данных)").color(Palette::MUTED).small());
                ui.label(
                    RichText::new(
                        "Бесплатно: TMDB (фильмы) · RAWG (игры). Ключи хранятся только локально.",
                    )
                    .small()
                    .color(Palette::MUTED),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("TMDB");
                    if ui.small_button("сайт").on_hover_text("themoviedb.org").clicked() {
                        let _ = open::that("https://www.themoviedb.org/settings/api");
                    }
                });
                ui.label(
                    RichText::new("Только короткий «Ключ API» (v3), не JWT «Ключ доступа»")
                        .small()
                        .color(Palette::MUTED),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut settings.tmdb_api_key)
                        .password(true)
                        .desired_width(320.0)
                        .hint_text("32 hex-символа, не eyJ…"),
                );
                ui.horizontal(|ui| {
                    ui.label("RAWG");
                    if ui.small_button("сайт").on_hover_text("rawg.io/apidocs").clicked() {
                        let _ = open::that("https://rawg.io/apidocs");
                    }
                });
                ui.add(
                    egui::TextEdit::singleline(&mut settings.rawg_api_key)
                        .password(true)
                        .desired_width(320.0)
                        .hint_text("для игр"),
                );

                ui.add_space(12.0);
                ui.label(RichText::new("Прокси (Hiddify и т.п.)").color(Palette::MUTED).small());
                ui.label(
                    RichText::new("Если TMDB режется — укажи локальный HTTP-прокси")
                        .small()
                        .color(Palette::MUTED),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut settings.http_proxy)
                        .desired_width(320.0)
                        .hint_text("127.0.0.1:12334"),
                );
                if ui
                    .small_button("Подставить 127.0.0.1:12334")
                    .clicked()
                {
                    settings.http_proxy = "127.0.0.1:12334".into();
                }

                ui.add_space(12.0);
                if ui.button("Сохранить").clicked() {
                    result = DialogResult::SettingsSaved;
                    flags.show_settings = false;
                }
            });
        if !open {
            flags.show_settings = false;
        }
    }

    if flags.show_add_field {
        let mut open = true;
        egui::Window::new("Новый критерий")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(280.0);
                ui.label("Название");
                ui.add(
                    egui::TextEdit::singleline(&mut flags.add_field_name)
                        .desired_width(260.0)
                        .hint_text("Например: Юмор"),
                );
                ui.add_space(6.0);
                ui.label("Значение");
                ui.add(egui::Slider::new(&mut flags.add_field_value, 0.0..=10.0).step_by(0.5));
                ui.checkbox(
                    &mut flags.add_field_to_template,
                    "Запомнить для новых записей этого типа",
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Добавить").clicked() {
                        let name = flags.add_field_name.trim().to_string();
                        if !name.is_empty() {
                            result = DialogResult::FieldAdded {
                                name,
                                value: flags.add_field_value,
                                to_template: flags.add_field_to_template,
                            };
                            flags.add_field_name.clear();
                            flags.add_field_value = 0.0;
                            flags.add_field_to_template = false;
                            flags.show_add_field = false;
                        }
                    }
                    if ui.button("Отмена").clicked() {
                        flags.show_add_field = false;
                    }
                });
            });
        if !open {
            flags.show_add_field = false;
        }
    }

    if flags.show_cover_url {
        let mut open = true;
        egui::Window::new("Обложка по URL")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label("Ссылка на изображение");
                ui.add(
                    egui::TextEdit::singleline(&mut flags.cover_url_input)
                        .desired_width(340.0)
                        .hint_text("https://…"),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Загрузить").clicked() {
                        let url = flags.cover_url_input.trim().to_string();
                        if !url.is_empty() {
                            result = DialogResult::CoverUrl(url);
                            flags.cover_url_input.clear();
                            flags.show_cover_url = false;
                        }
                    }
                    if ui.button("Отмена").clicked() {
                        flags.show_cover_url = false;
                    }
                });
            });
        if !open {
            flags.show_cover_url = false;
        }
    }

    if flags.show_delete_confirm {
        if let Some(id) = flags.delete_target {
            let mut open = true;
            egui::Window::new("Удалить запись?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label("Действие нельзя отменить.");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::Button::new(
                                RichText::new("Удалить").color(Palette::DANGER),
                            ))
                            .clicked()
                        {
                            result = DialogResult::DeleteConfirmed(id);
                            flags.show_delete_confirm = false;
                            flags.delete_target = None;
                        }
                        if ui.button("Отмена").clicked() {
                            result = DialogResult::DeleteCancelled;
                            flags.show_delete_confirm = false;
                            flags.delete_target = None;
                        }
                    });
                });
            if !open {
                flags.show_delete_confirm = false;
                flags.delete_target = None;
            }
        }
    }

    if flags.show_api_search {
        if let Some(kind) = api_kind {
            let provider = api::provider_name(kind);
            let mut open = true;
            egui::Window::new(format!("Поиск · {provider}"))
                .collapsible(false)
                .resizable(true)
                .default_size([480.0, 420.0])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(match kind {
                            MediaKind::Movie => "TMDB · фильмы (название, год, описание, постер)",
                            MediaKind::Game => "RAWG · игры (название, год, платформы, обложка)",
                        })
                        .small()
                        .color(Palette::MUTED),
                    );
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut flags.api_query)
                                .desired_width(300.0)
                                .hint_text("Название…"),
                        );
                        let enter = resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let go = ui
                            .add_enabled(!flags.api_loading, egui::Button::new("Искать"))
                            .clicked()
                            || enter;
                        if go && !flags.api_loading {
                            result = DialogResult::ApiSearchRun;
                        }
                    });

                    if flags.api_loading {
                        ui.label(RichText::new("Загрузка…").color(Palette::MUTED));
                    }
                    if let Some(err) = &flags.api_error {
                        ui.label(RichText::new(err).color(Palette::DANGER));
                    }

                    ui.add_space(6.0);
                    ui.separator();

                    ScrollArea::vertical()
                        .max_height(280.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if flags.api_results.is_empty() && !flags.api_loading {
                                ui.label(
                                    RichText::new("Результаты появятся здесь")
                                        .color(Palette::MUTED)
                                        .small(),
                                );
                            }
                            let mut apply_idx = None;
                            for (i, hit) in flags.api_results.iter().enumerate() {
                                ui.group(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            let year = hit
                                                .year
                                                .map(|y| format!(" ({y})"))
                                                .unwrap_or_default();
                                            ui.label(
                                                RichText::new(format!("{}{year}", hit.title))
                                                    .strong(),
                                            );
                                            if let Some(p) = &hit.platform {
                                                ui.label(
                                                    RichText::new(p)
                                                        .small()
                                                        .color(Palette::MUTED),
                                                );
                                            }
                                            if !hit.overview.is_empty() {
                                                let short: String =
                                                    hit.overview.chars().take(120).collect();
                                                let ellipsis = if hit.overview.chars().count() > 120
                                                {
                                                    "…"
                                                } else {
                                                    ""
                                                };
                                                ui.label(
                                                    RichText::new(format!("{short}{ellipsis}"))
                                                        .small()
                                                        .color(Palette::MUTED),
                                                );
                                            }
                                            let cover_note = if hit.cover_url.is_some() {
                                                "есть обложка"
                                            } else {
                                                "без обложки"
                                            };
                                            ui.label(
                                                RichText::new(cover_note)
                                                    .small()
                                                    .color(Palette::MUTED),
                                            );
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .button(
                                                        RichText::new("Выбрать")
                                                            .color(Palette::ACCENT),
                                                    )
                                                    .clicked()
                                                {
                                                    apply_idx = Some(i);
                                                }
                                            },
                                        );
                                    });
                                });
                                ui.add_space(4.0);
                            }
                            if let Some(i) = apply_idx {
                                if let Some(hit) = flags.api_results.get(i).cloned() {
                                    result = DialogResult::ApiApply(hit);
                                    flags.show_api_search = false;
                                }
                            }
                        });
                });
            if !open {
                flags.show_api_search = false;
                flags.api_loading = false;
            }
        }
    }

    result
}
