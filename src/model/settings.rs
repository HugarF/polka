use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_true")]
    pub autosave: bool,
    /// Ignore zero-valued criteria when computing overall score
    #[serde(default = "default_true")]
    pub ignore_zero_scores: bool,
    #[serde(default)]
    pub tmdb_api_key: String,
    #[serde(default)]
    pub rawg_api_key: String,
    /// HTTP proxy for API/covers, e.g. `127.0.0.1:12334` (Hiddify)
    #[serde(default)]
    pub http_proxy: String,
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
        }
    }
}
