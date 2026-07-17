use eframe::egui::{self, Align, Layout, RichText, ScrollArea};

use crate::api::{self, SearchHit};
use crate::model::{ColorTheme, MediaKind, Settings};
use crate::storage::Paths;
use crate::ui::theme::Palette;
use crate::ui::widgets::{self, BtnKind};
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
    ApiSearchRun,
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
            .anchor(egui::Align2::CENTER_TOP, [0.0, 12.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Palette::panel())
                    .stroke(egui::Stroke::new(1.0, Palette::line()))
                    .corner_radius(0.0)
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        let color = if banner.is_error {
                            Palette::danger()
                        } else {
                            Palette::accent()
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&banner.text).size(13.0).color(color));
                            if widgets::icon_btn(ui, "×").clicked() {
                                flags.banner = None;
                            }
                        });
                    });
            });
    }

    if flags.show_settings {
        let mut open = true;
        egui::Window::new(
            RichText::new("Настройки")
                .size(14.0)
                .color(Palette::text()),
        )
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(widgets::panel_frame())
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_min_width(380.0);
            widgets::section_label(ui, "Данные");
            ui.label(
                RichText::new(paths.data_dir.display().to_string())
                    .size(12.0)
                    .color(Palette::text_dim()),
            );
            if widgets::text_btn(ui, "Открыть папку", BtnKind::Ghost).clicked() {
                let _ = open::that(&paths.data_dir);
            }

            widgets::hairline(ui);
            ui.add_space(4.0);
            widgets::quiet_check(ui, &mut settings.autosave, "Автосохранение");
            ui.add_space(4.0);
            widgets::quiet_check(
                ui,
                &mut settings.ignore_zero_scores,
                "Игнорировать нули в средней оценке",
            );

            widgets::hairline(ui);
            widgets::section_label(ui, "Палитра");
            ui.label(
                RichText::new("Меняется сразу, без перезапуска")
                    .size(11.5)
                    .color(Palette::muted()),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for t in ColorTheme::ALL {
                    let sel = settings.color_theme == t;
                    if widgets::chip(ui, t.label(), sel)
                        .on_hover_text(t.hint())
                        .clicked()
                    {
                        settings.color_theme = t;
                        // Persist palette immediately
                        result = DialogResult::SettingsSaved;
                    }
                }
            });

            widgets::hairline(ui);
            widgets::section_label(ui, "API");
            ui.label(
                RichText::new("TMDB · фильмы  ·  RAWG · игры. Ключи только локально.")
                    .size(11.5)
                    .color(Palette::muted()),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("TMDB").size(12.5).color(Palette::text_dim()));
                if widgets::text_btn(ui, "сайт", BtnKind::Ghost).clicked() {
                    let _ = open::that("https://www.themoviedb.org/settings/api");
                }
            });
            ui.label(
                RichText::new("Короткий Ключ API (v3), не JWT")
                    .size(11.0)
                    .color(Palette::muted_dim()),
            );
            password_field(ui, &mut settings.tmdb_api_key, "32 hex…");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("RAWG").size(12.5).color(Palette::text_dim()));
                if widgets::text_btn(ui, "сайт", BtnKind::Ghost).clicked() {
                    let _ = open::that("https://rawg.io/apidocs");
                }
            });
            password_field(ui, &mut settings.rawg_api_key, "ключ…");

            widgets::hairline(ui);
            widgets::section_label(ui, "Прокси");
            ui.label(
                RichText::new("Локальный HTTP, если API режется")
                    .size(11.5)
                    .color(Palette::muted()),
            );
            widgets::flat_edit_single(ui, &mut settings.http_proxy, 280.0, "127.0.0.1:12334");
            if widgets::text_btn(ui, "Подставить 127.0.0.1:12334", BtnKind::Ghost).clicked() {
                settings.http_proxy = "127.0.0.1:12334".into();
            }

            ui.add_space(14.0);
            if widgets::text_btn(ui, "Сохранить", BtnKind::Accent).clicked() {
                result = DialogResult::SettingsSaved;
                flags.show_settings = false;
            }
        });
        // Theme already applies live; saving settings persists palette too.
        if !open {
            flags.show_settings = false;
        }
    }

    if flags.show_add_field {
        let mut open = true;
        egui::Window::new(RichText::new("Новый критерий").size(14.0).color(Palette::text()))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(widgets::panel_frame())
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(300.0);
                widgets::field_label(ui, "Название");
                widgets::flat_edit_single(ui, &mut flags.add_field_name, 280.0, "Например: Юмор");
                ui.add_space(8.0);
                widgets::field_label(ui, "Значение");
                ui.add(egui::Slider::new(&mut flags.add_field_value, 0.0..=10.0).step_by(0.5));
                ui.add_space(6.0);
                widgets::quiet_check(
                    ui,
                    &mut flags.add_field_to_template,
                    "Запомнить для новых записей этого типа",
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if widgets::text_btn(ui, "Добавить", BtnKind::Accent).clicked() {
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
                    if widgets::text_btn(ui, "Отмена", BtnKind::Ghost).clicked() {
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
        egui::Window::new(RichText::new("Обложка по URL").size(14.0).color(Palette::text()))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(widgets::panel_frame())
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(380.0);
                widgets::field_label(ui, "Ссылка");
                widgets::flat_edit_single(ui, &mut flags.cover_url_input, 360.0, "https://…");
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if widgets::text_btn(ui, "Загрузить", BtnKind::Accent).clicked() {
                        let url = flags.cover_url_input.trim().to_string();
                        if !url.is_empty() {
                            result = DialogResult::CoverUrl(url);
                            flags.cover_url_input.clear();
                            flags.show_cover_url = false;
                        }
                    }
                    if widgets::text_btn(ui, "Отмена", BtnKind::Ghost).clicked() {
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
            egui::Window::new(RichText::new("Удалить запись?").size(14.0).color(Palette::text()))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .frame(widgets::panel_frame())
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new("Действие нельзя отменить.")
                            .size(13.0)
                            .color(Palette::muted()),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if widgets::text_btn(ui, "Удалить", BtnKind::Danger).clicked() {
                            result = DialogResult::DeleteConfirmed(id);
                            flags.show_delete_confirm = false;
                            flags.delete_target = None;
                        }
                        if widgets::text_btn(ui, "Отмена", BtnKind::Ghost).clicked() {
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
            egui::Window::new(
                RichText::new(format!("Поиск · {provider}"))
                    .size(14.0)
                    .color(Palette::text()),
            )
            .collapsible(false)
            .resizable(true)
            .default_size([500.0, 440.0])
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(widgets::panel_frame())
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(match kind {
                        MediaKind::Movie => "TMDB — название, год, описание, постер",
                        MediaKind::Game => "RAWG — название, год, платформы, обложка",
                    })
                    .size(11.5)
                    .color(Palette::muted()),
                );
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    let resp =
                        widgets::flat_edit_single(ui, &mut flags.api_query, 320.0, "Название…");
                    let enter =
                        resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let go = (!flags.api_loading
                        && widgets::text_btn(ui, "Искать", BtnKind::Accent).clicked())
                        || enter;
                    if go && !flags.api_loading {
                        result = DialogResult::ApiSearchRun;
                    }
                });

                if flags.api_loading {
                    ui.label(RichText::new("Загрузка…").size(12.0).color(Palette::muted()));
                }
                if let Some(err) = &flags.api_error {
                    ui.label(RichText::new(err).size(12.0).color(Palette::danger()));
                }

                ui.add_space(8.0);
                widgets::hairline(ui);

                ScrollArea::vertical()
                    .max_height(300.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if flags.api_results.is_empty() && !flags.api_loading {
                            ui.label(
                                RichText::new("Результаты появятся здесь")
                                    .size(12.0)
                                    .color(Palette::muted_dim()),
                            );
                        }
                        let mut apply_idx = None;
                        for (i, hit) in flags.api_results.iter().enumerate() {
                            egui::Frame::new()
                                .fill(Palette::surface_lo())
                                .corner_radius(0.0)
                                .inner_margin(egui::Margin::symmetric(12, 10))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            let year = hit
                                                .year
                                                .map(|y| format!("  ·  {y}"))
                                                .unwrap_or_default();
                                            ui.label(
                                                RichText::new(format!("{}{year}", hit.title))
                                                    .size(13.5)
                                                    .color(Palette::text()),
                                            );
                                            if let Some(p) = &hit.platform {
                                                ui.label(
                                                    RichText::new(p)
                                                        .size(11.5)
                                                        .color(Palette::muted()),
                                                );
                                            }
                                            if !hit.overview.is_empty() {
                                                let short: String =
                                                    hit.overview.chars().take(110).collect();
                                                let ellipsis =
                                                    if hit.overview.chars().count() > 110 {
                                                        "…"
                                                    } else {
                                                        ""
                                                    };
                                                ui.label(
                                                    RichText::new(format!("{short}{ellipsis}"))
                                                        .size(11.5)
                                                        .color(Palette::muted_dim()),
                                                );
                                            }
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if widgets::text_btn(
                                                    ui,
                                                    "Выбрать",
                                                    BtnKind::Accent,
                                                )
                                                .clicked()
                                                {
                                                    apply_idx = Some(i);
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(6.0);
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

fn password_field(ui: &mut egui::Ui, text: &mut String, hint: &str) {
    let frame = egui::Frame::new()
        .fill(Palette::surface_lo())
        .corner_radius(0.0)
        .inner_margin(egui::Margin::symmetric(10, 6));
    frame.show(ui, |ui| {
        ui.add(
            egui::TextEdit::singleline(text)
                .password(true)
                .frame(egui::Frame::NONE)
                .desired_width(340.0)
                .text_color(Palette::text())
                .hint_text(RichText::new(hint).color(Palette::muted_dim())),
        );
    });
}
