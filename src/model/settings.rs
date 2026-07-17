use serde::{Deserialize, Serialize};

/// Visual theme — applied live, no restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ColorTheme {
    /// Cool graphite + steel accent (default)
    #[default]
    Graphite,
    /// Deeper blue-slate
    Slate,
    /// Cold frost blue
    Frost,
    /// Pure monochrome
    Noir,
}

impl ColorTheme {
    pub const ALL: [ColorTheme; 4] = [
        ColorTheme::Graphite,
        ColorTheme::Slate,
        ColorTheme::Frost,
        ColorTheme::Noir,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ColorTheme::Graphite => "Graphite",
            ColorTheme::Slate => "Slate",
            ColorTheme::Frost => "Frost",
            ColorTheme::Noir => "Noir",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            ColorTheme::Graphite => "сталь / нейтральный",
            ColorTheme::Slate => "сине-серый",
            ColorTheme::Frost => "холодный голубой",
            ColorTheme::Noir => "ч/б",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_true")]
    pub autosave: bool,
    #[serde(default = "default_true")]
    pub ignore_zero_scores: bool,
    #[serde(default)]
    pub tmdb_api_key: String,
    #[serde(default)]
    pub rawg_api_key: String,
    #[serde(default)]
    pub http_proxy: String,
    #[serde(default)]
    pub color_theme: ColorTheme,
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autosave: true,
            ignore_zero_scores: true,
            tmdb_api_key: String::new(),
            rawg_api_key: String::new(),
            http_proxy: String::new(),
            color_theme: ColorTheme::Graphite,
        }
    }
}
