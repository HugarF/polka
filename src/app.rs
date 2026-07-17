use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui;
use uuid::Uuid;

use crate::api::{self, SearchHit};
use crate::model::{Entry, Library, MediaKind, RatingField, Settings};
use crate::storage::{self, Paths};
use crate::ui::detail::{self, DetailAction};
use crate::ui::dialogs::{self, DialogResult};
use crate::ui::filter_panel;
use crate::ui::gallery::{self, GalleryAction};
use crate::ui::theme;
use crate::ui::top_bar;
use crate::ui::{FilterState, Screen, UiFlags};

type ApiSearchRx = Receiver<Result<Vec<SearchHit>, String>>;

pub struct PolkaApp {
    paths: Paths,
    library: Library,
    settings: Settings,
    screen: Screen,
    active_tab: MediaKind,
    search: String,
    filters: FilterState,
    ui_flags: UiFlags,
    dirty: bool,
    last_edit: Option<Instant>,
    last_save_ok: bool,
    status_msg: String,
    pending_detail: Option<(Uuid, DetailAction)>,
    api_search_rx: Option<ApiSearchRx>,
}

impl PolkaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);

        let paths = Paths::resolve().unwrap_or_else(|e| {
            eprintln!("{e}");
            let data_dir = std::env::current_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."))
                .join("polka-data");
            Paths {
                library: data_dir.join("library.json"),
                settings: data_dir.join("settings.json"),
                covers: data_dir.join("covers"),
                data_dir,
            }
        });
        let _ = paths.ensure_dirs();

        let mut ui_flags = UiFlags::default();
        let library = storage::load_library(&paths).unwrap_or_else(|e| {
            ui_flags.error(e);
            Library::default()
        });
        let settings = storage::load_settings(&paths).unwrap_or_else(|e| {
            ui_flags.error(e);
            Settings::default()
        });
        theme::apply(&cc.egui_ctx, settings.color_theme);

        Self {
            paths,
            library,
            settings,
            screen: Screen::Gallery,
            active_tab: MediaKind::Movie,
            search: String::new(),
            filters: FilterState::default(),
            ui_flags,
            dirty: false,
            last_edit: None,
            last_save_ok: true,
            status_msg: String::new(),
            pending_detail: None,
            api_search_rx: None,
        }
    }

    fn detail_kind(&self) -> Option<MediaKind> {
        match self.screen {
            Screen::Detail { id } => self.library.get(id).map(|e| e.kind),
            Screen::Gallery => None,
        }
    }

    fn start_api_search(&mut self) {
        let Some(kind) = self.detail_kind() else {
            return;
        };
        let query = self.ui_flags.api_query.clone();
        let key = api::key_for(
            kind,
            &self.settings.tmdb_api_key,
            &self.settings.rawg_api_key,
        )
        .to_string();
        let proxy = self.settings.http_proxy.clone();

        self.ui_flags.api_loading = true;
        self.ui_flags.api_error = None;
        self.ui_flags.api_results.clear();

        let (tx, rx) = mpsc::channel();
        self.api_search_rx = Some(rx);

        std::thread::spawn(move || {
            let result = api::search(kind, &query, &key, &proxy);
            let _ = tx.send(result);
        });
    }

    fn poll_api_search(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.api_search_rx.as_ref() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(hits)) => {
                self.ui_flags.api_loading = false;
                self.ui_flags.api_results = hits;
                if self.ui_flags.api_results.is_empty() {
                    self.ui_flags.api_error = Some("Ничего не найдено".into());
                }
                self.api_search_rx = None;
                ctx.request_repaint();
            }
            Ok(Err(e)) => {
                self.ui_flags.api_loading = false;
                self.ui_flags.api_error = Some(e);
                self.api_search_rx = None;
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.ui_flags.api_loading = false;
                self.ui_flags.api_error = Some("Поиск прерван".into());
                self.api_search_rx = None;
            }
        }
    }

    fn apply_api_hit(&mut self, mut hit: SearchHit) {
        let Screen::Detail { id } = self.screen else {
            return;
        };
        let Some(kind) = self.library.get(id).map(|e| e.kind) else {
            return;
        };
        let key = api::key_for(
            kind,
            &self.settings.tmdb_api_key,
            &self.settings.rawg_api_key,
        )
        .to_string();
        let proxy = self.settings.http_proxy.clone();

        // Enrich description for games (blocking — one extra request)
        api::enrich_description(kind, &mut hit, &key, &proxy);

        // Download cover first (needs id)
        let cover_rel = hit.cover_url.as_ref().and_then(|url| {
            match storage::import_cover_url(&self.paths, id, url, &proxy) {
                Ok(rel) => Some(rel),
                Err(e) => {
                    self.ui_flags.error(format!("Обложка: {e}"));
                    None
                }
            }
        });

        if let Some(e) = self.library.get_mut(id) {
            if !hit.title.is_empty() {
                e.title = hit.title;
            }
            if hit.year.is_some() {
                e.year = hit.year;
            }
            if !hit.overview.trim().is_empty() {
                // Only fill empty description, don't wipe user notes
                if e.description.trim().is_empty() {
                    e.description = hit.overview;
                } else {
                    // Prefer API text if user hasn't written much
                    e.description = hit.overview;
                }
            }
            if kind == MediaKind::Game {
                if let Some(p) = hit.platform {
                    e.platform = Some(p);
                }
            }
            if let Some(rel) = cover_rel {
                if let Some(old) = e.cover.local_relpath.take() {
                    storage::remove_cover_file(&self.paths, &old);
                }
                e.cover.local_relpath = Some(rel);
                e.cover.source_url = hit.cover_url;
            }
            e.touch();
            self.mark_dirty();
            self.ui_flags.info("Данные подставлены");
        }
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_edit = Some(Instant::now());
    }

    fn save_now(&mut self) {
        match storage::save_library(&self.paths, &self.library) {
            Ok(()) => {
                self.dirty = false;
                self.last_save_ok = true;
                self.status_msg = "Сохранено".into();
            }
            Err(e) => {
                self.last_save_ok = false;
                self.ui_flags.error(format!("Ошибка сохранения: {e}"));
            }
        }
        let _ = storage::save_settings(&self.paths, &self.settings);
    }

    fn maybe_autosave(&mut self) {
        if !self.settings.autosave || !self.dirty {
            return;
        }
        if let Some(t) = self.last_edit {
            if t.elapsed() >= Duration::from_millis(500) {
                self.save_now();
            }
        }
    }

    fn add_entry(&mut self) {
        let entry = Entry::new(self.active_tab);
        let id = self.library.add(entry);
        self.screen = Screen::Detail { id };
        self.mark_dirty();
    }

    fn handle_gallery(&mut self, action: GalleryAction) {
        match action {
            GalleryAction::Open(id) => {
                self.screen = Screen::Detail { id };
            }
            GalleryAction::Add => self.add_entry(),
        }
    }

    fn handle_detail(&mut self, id: Uuid, action: DetailAction) {
        match action {
            DetailAction::Back => {
                self.screen = Screen::Gallery;
            }
            DetailAction::Delete => {
                self.ui_flags.show_delete_confirm = true;
                self.ui_flags.delete_target = Some(id);
            }
            DetailAction::Duplicate => {
                if let Some(e) = self.library.get(id).cloned() {
                    let dup = e.duplicate();
                    let new_id = self.library.add(dup);
                    self.screen = Screen::Detail { id: new_id };
                    self.mark_dirty();
                }
            }
            DetailAction::Changed => {
                self.mark_dirty();
            }
            DetailAction::PickCoverFile => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Изображения", &["png", "jpg", "jpeg", "webp", "gif"])
                    .pick_file()
                {
                    match storage::import_cover_file(&self.paths, id, &path) {
                        Ok(rel) => {
                            if let Some(e) = self.library.get_mut(id) {
                                if let Some(old) = e.cover.local_relpath.take() {
                                    storage::remove_cover_file(&self.paths, &old);
                                }
                                e.cover.local_relpath = Some(rel);
                                e.cover.source_url = None;
                                e.touch();
                                self.mark_dirty();
                            }
                        }
                        Err(err) => self.ui_flags.error(err),
                    }
                }
            }
            DetailAction::OpenCoverUrl => {
                self.ui_flags.show_cover_url = true;
                self.ui_flags.cover_url_input.clear();
            }
            DetailAction::ClearCover => {
                if let Some(e) = self.library.get_mut(id) {
                    if let Some(old) = e.cover.local_relpath.take() {
                        storage::remove_cover_file(&self.paths, &old);
                    }
                    e.cover.source_url = None;
                    e.touch();
                    self.mark_dirty();
                }
            }
            DetailAction::AddField => {
                self.ui_flags.show_add_field = true;
                self.ui_flags.add_field_name.clear();
                self.ui_flags.add_field_value = 0.0;
                self.ui_flags.add_field_to_template = false;
            }
            DetailAction::RemoveField(idx) => {
                if let Some(e) = self.library.get_mut(id) {
                    if idx < e.fields.len() && !e.fields[idx].is_builtin {
                        e.fields.remove(idx);
                        e.touch();
                        self.mark_dirty();
                    }
                }
            }
            DetailAction::OpenApiSearch => {
                // Prefill query from current title
                let title = self
                    .library
                    .get(id)
                    .map(|e| e.title.clone())
                    .unwrap_or_default();
                self.ui_flags.api_query = title;
                self.ui_flags.api_results.clear();
                self.ui_flags.api_error = None;
                self.ui_flags.api_loading = false;
                self.ui_flags.show_api_search = true;
            }
        }
    }

    fn handle_dialog(&mut self, result: DialogResult) {
        match result {
            DialogResult::None => {}
            DialogResult::SettingsSaved => {
                if let Err(e) = storage::save_settings(&self.paths, &self.settings) {
                    self.ui_flags.error(e);
                } else {
                    self.ui_flags.info("Настройки сохранены");
                }
            }
            DialogResult::FieldAdded {
                name,
                value,
                to_template,
            } => {
                if let Screen::Detail { id } = self.screen {
                    if let Some(e) = self.library.get_mut(id) {
                        e.fields.push(RatingField::custom(&name, value));
                        e.touch();
                        let kind = e.kind;
                        if to_template {
                            self.library.field_templates.remember(kind, &name);
                        }
                        self.mark_dirty();
                    }
                }
            }
            DialogResult::CoverUrl(url) => {
                if let Screen::Detail { id } = self.screen {
                    let proxy = self.settings.http_proxy.clone();
                    match storage::import_cover_url(&self.paths, id, &url, &proxy) {
                        Ok(rel) => {
                            if let Some(e) = self.library.get_mut(id) {
                                if let Some(old) = e.cover.local_relpath.take() {
                                    storage::remove_cover_file(&self.paths, &old);
                                }
                                e.cover.local_relpath = Some(rel);
                                e.cover.source_url = Some(url);
                                e.touch();
                                self.mark_dirty();
                            }
                        }
                        Err(err) => self.ui_flags.error(err),
                    }
                }
            }
            DialogResult::DeleteConfirmed(id) => {
                if let Some(removed) = self.library.remove(id) {
                    if let Some(rel) = removed.cover.local_relpath.as_ref() {
                        storage::remove_cover_file(&self.paths, rel);
                    }
                    self.screen = Screen::Gallery;
                    self.mark_dirty();
                }
            }
            DialogResult::DeleteCancelled => {}
            DialogResult::ApiSearchRun => {
                self.start_api_search();
            }
            DialogResult::ApiApply(hit) => {
                self.apply_api_hit(hit);
            }
        }
    }
}

impl eframe::App for PolkaApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if matches!(self.screen, Screen::Detail { .. }) {
                self.screen = Screen::Gallery;
            }
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) {
            self.add_entry();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            self.save_now();
        }

        let api_kind = self.detail_kind();
        // Live theme (no restart)
        theme::apply(ctx, self.settings.color_theme);

        let dialog_result = dialogs::show_all(
            ctx,
            &mut self.ui_flags,
            &mut self.settings,
            &self.paths,
            api_kind,
        );
        self.handle_dialog(dialog_result);
        self.poll_api_search(ctx);

        self.maybe_autosave();

        if self.dirty {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let panel_frame = egui::Frame::new()
            .fill(theme::Palette::bg())
            .inner_margin(egui::Margin::symmetric(14, 6));

        egui::Panel::top("top")
            .frame(panel_frame)
            .show_separator_line(false)
            .show(ui, |ui| {
                let act = top_bar::show(ui, &mut self.active_tab, &mut self.search);
                if act.add {
                    self.add_entry();
                }
                if act.open_settings {
                    self.ui_flags.show_settings = true;
                }
            });

        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(theme::Palette::bg())
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show_separator_line(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let n = self.library.count_of(self.active_tab);
                    let dirty = if self.dirty { "  ·  не сохранено" } else { "" };
                    let save = if self.last_save_ok {
                        self.status_msg.as_str()
                    } else {
                        "ошибка сохранения"
                    };
                    ui.label(
                        egui::RichText::new(format!("{n} записей{dirty}  ·  {save}"))
                            .size(11.5)
                            .color(theme::Palette::muted_dim()),
                    );
                });
            });

        match self.screen.clone() {
            Screen::Gallery => {
                egui::Panel::left("filters")
                    .default_size(208.0)
                    .resizable(true)
                    .size_range(170.0..=280.0)
                    .frame(
                        egui::Frame::new()
                            .fill(theme::Palette::bg())
                            .inner_margin(egui::Margin {
                                left: 12,
                                right: 10,
                                top: 4,
                                bottom: 8,
                            }),
                    )
                    .show_separator_line(false)
                    .show(ui, |ui| {
                        filter_panel::show(ui, &mut self.filters);
                    });

                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(theme::Palette::bg())
                            .inner_margin(egui::Margin::symmetric(12, 8)),
                    )
                    .show(ui, |ui| {
                        if let Some(a) = gallery::show(
                            ui,
                            &self.library,
                            &self.paths,
                            self.active_tab,
                            &self.search,
                            &self.filters,
                            self.settings.ignore_zero_scores,
                        ) {
                            self.handle_gallery(a);
                        }
                    });
            }
            Screen::Detail { id } => {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(theme::Palette::bg())
                            .inner_margin(egui::Margin::symmetric(18, 12)),
                    )
                    .show(ui, |ui| {
                        let ignore = self.settings.ignore_zero_scores;
                        if let Some(idx) = self.library.entries.iter().position(|e| e.id == id) {
                            let entry = &mut self.library.entries[idx];
                            if let Some(a) = detail::show(ui, entry, &self.paths, ignore) {
                                self.pending_detail = Some((id, a));
                            }
                        } else {
                            self.screen = Screen::Gallery;
                        }
                    });
                if let Some((id, a)) = self.pending_detail.take() {
                    self.handle_detail(id, a);
                }
            }
        }
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        self.save_now();
    }

    fn on_exit(&mut self) {
        self.save_now();
    }
}
