use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::score;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MediaKind {
    #[default]
    Movie,
    Game,
}

impl MediaKind {
    pub fn label(self) -> &'static str {
        match self {
            MediaKind::Movie => "Фильмы",
            MediaKind::Game => "Игры",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Status {
    #[default]
    Planned,
    InProgress,
    Completed,
    Dropped,
    Rewatch,
}

impl Status {
    pub const ALL: [Status; 5] = [
        Status::Planned,
        Status::InProgress,
        Status::Completed,
        Status::Dropped,
        Status::Rewatch,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Status::Planned => "Запланировано",
            Status::InProgress => "В процессе",
            Status::Completed => "Завершено",
            Status::Dropped => "Брошено",
            Status::Rewatch => "Пересмотр",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingField {
    pub id: String,
    pub name: String,
    pub value: f32,
    #[serde(default = "default_weight")]
    pub weight: f32,
    #[serde(default)]
    pub is_builtin: bool,
}

fn default_weight() -> f32 {
    1.0
}

impl RatingField {
    pub fn builtin(name: &str) -> Self {
        Self {
            id: slugify(name),
            name: name.to_string(),
            value: 0.0,
            weight: 1.0,
            is_builtin: true,
        }
    }

    pub fn custom(name: impl Into<String>, value: f32) -> Self {
        let name = name.into();
        Self {
            id: format!("custom-{}", Uuid::new_v4()),
            name,
            value: value.clamp(0.0, 10.0),
            weight: 1.0,
            is_builtin: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Cover {
    /// Relative path under data_dir/covers/
    pub local_relpath: Option<String>,
    /// Original URL if downloaded
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: Uuid,
    pub kind: MediaKind,
    pub title: String,
    pub year: Option<u16>,
    pub status: Status,
    pub fields: Vec<RatingField>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub cover: Cover,
    pub platform: Option<String>,
    pub runtime_min: Option<u16>,
    pub hours_played: Option<f32>,
    #[serde(default)]
    pub favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entry {
    pub fn new(kind: MediaKind) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            kind,
            title: String::new(),
            year: None,
            status: Status::Planned,
            fields: builtin_fields(kind),
            description: String::new(),
            notes: String::new(),
            tags: Vec::new(),
            cover: Cover::default(),
            platform: None,
            runtime_min: None,
            hours_played: None,
            favorite: false,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }

    pub fn display_title(&self) -> &str {
        let t = self.title.trim();
        if t.is_empty() {
            "Без названия"
        } else {
            t
        }
    }

    pub fn overall(&self, ignore_zeros: bool) -> Option<f32> {
        score::overall(&self.fields, ignore_zeros)
    }

    pub fn overall_display(&self, ignore_zeros: bool) -> String {
        match self.overall(ignore_zeros) {
            Some(s) => format!("{s:.1}"),
            None => "—".to_string(),
        }
    }

    pub fn duplicate(&self) -> Self {
        let mut e = self.clone();
        e.id = Uuid::new_v4();
        e.title = if self.title.trim().is_empty() {
            self.title.clone()
        } else {
            format!("{} (копия)", self.title)
        };
        e.cover = Cover::default(); // don't share cover file ownership ambiguously
        e.created_at = Utc::now();
        e.updated_at = e.created_at;
        e
    }
}

pub fn builtin_fields(kind: MediaKind) -> Vec<RatingField> {
    let names: &[&str] = match kind {
        MediaKind::Movie => &[
            "Сюжет",
            "Актёрская игра",
            "Визуал",
            "Саундтрек",
            "Режиссура",
            "Атмосфера",
            "Оригинальность",
            "Эмоциональный отклик",
            "Темп",
            "Финал",
        ],
        MediaKind::Game => &[
            "Геймплей",
            "Сюжет",
            "Графика",
            "Звук",
            "Атмосфера",
            "Реиграбельность",
            "Баланс сложности",
            "UI/UX",
            "Оптимизация",
            "Ценность",
        ],
    };
    names.iter().map(|n| RatingField::builtin(n)).collect()
}

fn slugify(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_lowercase().next().unwrap_or(c)
            } else {
                '-'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_entry_has_ten_fields() {
        let m = Entry::new(MediaKind::Movie);
        let g = Entry::new(MediaKind::Game);
        assert_eq!(m.fields.len(), 10);
        assert_eq!(g.fields.len(), 10);
        assert!(m.fields.iter().all(|f| f.is_builtin));
    }
}
