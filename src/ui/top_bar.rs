use eframe::egui::{self, Align, Layout, RichText};

use crate::model::MediaKind;
use crate::ui::theme::Palette;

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

    ui.horizontal(|ui| {
        ui.label(RichText::new("Media Rater").strong().color(Palette::TEXT));
        ui.add_space(16.0);

        tab_button(ui, active_tab, MediaKind::Movie);
        tab_button(ui, active_tab, MediaKind::Game);

        ui.add_space(12.0);

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(egui::Button::new(RichText::new("⚙").color(Palette::MUTED)).frame(false))
                .on_hover_text("Настройки")
                .clicked()
            {
                action.open_settings = true;
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("+").strong().color(Palette::ACCENT))
                        .frame(false),
                )
                .on_hover_text("Добавить")
                .clicked()
            {
                action.add = true;
            }

            ui.add(
                egui::TextEdit::singleline(search)
                    .hint_text("Поиск…")
                    .desired_width(200.0),
            );
        });
    });

    action
}

fn tab_button(ui: &mut egui::Ui, active: &mut MediaKind, kind: MediaKind) {
    let selected = *active == kind;
    let text = if selected {
        RichText::new(kind.label()).strong().color(Palette::ACCENT)
    } else {
        RichText::new(kind.label()).color(Palette::MUTED)
    };
    if ui
        .add(egui::Button::new(text).frame(false))
        .clicked()
    {
        *active = kind;
    }
}
