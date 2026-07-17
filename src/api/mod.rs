mod rawg;
mod tmdb;

use crate::model::MediaKind;

/// One hit from TMDB / RAWG — enough to fill an Entry.
#[derive(Debug, Clone)]
pub struct SearchHit {
    pub title: String,
    pub year: Option<u16>,
    pub overview: String,
    /// Full HTTPS URL to poster/cover, if any
    pub cover_url: Option<String>,
    /// Game platform labels joined, if any
    pub platform: Option<String>,
    pub source_label: String,
    /// External DB id (TMDB movie id / RAWG game id) for detail fetch
    pub external_id: Option<String>,
}

pub fn search(
    kind: MediaKind,
    query: &str,
    api_key: &str,
    proxy: &str,
) -> Result<Vec<SearchHit>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Err("Введите название для поиска".into());
    }
    if api_key.trim().is_empty() {
        return Err(match kind {
            MediaKind::Movie => "Нет TMDB API key — откройте ⚙ Настройки".into(),
            MediaKind::Game => "Нет RAWG API key — откройте ⚙ Настройки".into(),
        });
    }
    match kind {
        MediaKind::Movie => tmdb::search_movies(q, api_key, proxy),
        MediaKind::Game => rawg::search_games(q, api_key, proxy),
    }
}

/// Enrich hit with description if missing (RAWG).
pub fn enrich_description(kind: MediaKind, hit: &mut SearchHit, api_key: &str, proxy: &str) {
    if !hit.overview.trim().is_empty() {
        return;
    }
    if kind != MediaKind::Game {
        return;
    }
    let Some(id) = hit.external_id.as_deref() else {
        return;
    };
    if let Some(desc) = rawg::fetch_description(id, api_key, proxy) {
        hit.overview = desc;
    }
}

pub fn key_for<'a>(kind: MediaKind, tmdb: &'a str, rawg: &'a str) -> &'a str {
    match kind {
        MediaKind::Movie => tmdb,
        MediaKind::Game => rawg,
    }
}

pub fn provider_name(kind: MediaKind) -> &'static str {
    match kind {
        MediaKind::Movie => "TMDB",
        MediaKind::Game => "RAWG",
    }
}
