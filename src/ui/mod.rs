pub mod card;
pub mod detail;
pub mod dialogs;
pub mod filter_panel;
pub mod gallery;
pub mod theme;
pub mod top_bar;
pub mod widgets;

use crate::model::Status;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Title,
    Year,
    Score,
    Updated,
}

impl SortBy {
    pub const ALL: [SortBy; 4] = [SortBy::Title, SortBy::Year, SortBy::Score, SortBy::Updated];

    pub fn label(self) -> &'static str {
        match self {
            SortBy::Title => "Название",
            SortBy::Year => "Год",
            SortBy::Score => "Оценка",
            SortBy::Updated => "Обновлено",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FilterState {
    pub statuses: Vec<Status>,
    pub score_min: f32,
    pub score_max: f32,
    pub sort_by: SortBy,
    pub sort_desc: bool,
    pub year_min: String,
    pub year_max: String,
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            statuses: Status::ALL.to_vec(),
            score_min: 0.0,
            score_max: 10.0,
            sort_by: SortBy::Updated,
            sort_desc: true,
            year_min: String::new(),
            year_max: String::new(),
        }
    }
}

impl FilterState {
    pub fn status_enabled(&self, s: Status) -> bool {
        self.statuses.contains(&s)
    }

    pub fn toggle_status(&mut self, s: Status) {
        if let Some(i) = self.statuses.iter().position(|x| *x == s) {
            self.statuses.remove(i);
        } else {
            self.statuses.push(s);
        }
    }
}

#[derive(Debug, Clone)]
pub enum Screen {
    Gallery,
    Detail { id: uuid::Uuid },
}

#[derive(Debug, Clone, Default)]
pub struct UiFlags {
    pub show_settings: bool,
    pub show_add_field: bool,
    pub show_cover_url: bool,
    pub show_delete_confirm: bool,
    pub show_api_search: bool,
    pub delete_target: Option<uuid::Uuid>,
    pub add_field_name: String,
    pub add_field_value: f32,
    pub add_field_to_template: bool,
    pub cover_url_input: String,
    pub api_query: String,
    pub api_loading: bool,
    pub api_error: Option<String>,
    pub api_results: Vec<crate::api::SearchHit>,
    pub banner: Option<Banner>,
}

#[derive(Debug, Clone)]
pub struct Banner {
    pub text: String,
    pub is_error: bool,
}

impl UiFlags {
    pub fn error(&mut self, msg: impl Into<String>) {
        self.banner = Some(Banner {
            text: msg.into(),
            is_error: true,
        });
    }

    pub fn info(&mut self, msg: impl Into<String>) {
        self.banner = Some(Banner {
            text: msg.into(),
            is_error: false,
        });
    }
}
