use eframe::egui::{self, Align, Layout, RichText};

use crate::model::MediaKind;
use crate::ui::theme::Palette;
use crate::ui::widgets::{self, BtnKind};

pub struct TopBarAction {
    pub add: bool,
    pub open_settings: bool,
}

pub fn show(
    ui: &mut egui::Ui,
    active_tab: &mut MediaKind,
    search: &mut String,
) -> TopBarAction {
    let mut action = TopBarAction {
        add: false,
        open_settings: false,
    };

    // Slight vertical breathing room inside panel
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.label(
            RichText::new("Polka")
                .size(15.0)
                .strong()
                .color(Palette::text())
                .extra_letter_spacing(0.6),
        );

        ui.add_space(20.0);

        if widgets::nav_tab(ui, MediaKind::Movie.label(), *active_tab == MediaKind::Movie)
            .clicked()
        {
            *active_tab = MediaKind::Movie;
        }
        ui.add_space(4.0);
        if widgets::nav_tab(ui, MediaKind::Game.label(), *active_tab == MediaKind::Game).clicked()
        {
            *active_tab = MediaKind::Game;
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(4.0);
            if widgets::icon_btn(ui, "⚙").on_hover_text("Настройки").clicked() {
                action.open_settings = true;
            }
            ui.add_space(2.0);
            if widgets::text_btn(ui, "＋  Добавить", BtnKind::Accent)
                .on_hover_text("Новая запись (Ctrl+N)")
                .clicked()
            {
                action.add = true;
            }
            ui.add_space(8.0);
            widgets::search_field(ui, search, 220.0);
        });
    });
    ui.add_space(4.0);
    widgets::hairline(ui);

    action
}
