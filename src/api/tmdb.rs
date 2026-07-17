use serde::Deserialize;

use super::SearchHit;
use crate::http;

const BASE: &str = "https://api.themoviedb.org/3";
const IMG: &str = "https://image.tmdb.org/t/p/w500";

#[derive(Debug, Deserialize)]
struct SearchResponse {
    results: Vec<MovieResult>,
}

#[derive(Debug, Deserialize)]
struct MovieResult {
    id: Option<u64>,
    title: Option<String>,
    original_title: Option<String>,
    overview: Option<String>,
    release_date: Option<String>,
    poster_path: Option<String>,
}

pub fn search_movies(query: &str, api_key: &str, proxy: &str) -> Result<Vec<SearchHit>, String> {
    // Only the short v3 key works as ?api_key=
    let key = api_key.trim();
    if key.starts_with("eyJ") {
        return Err(
            "Похоже, вставлен JWT (Ключ доступа), а нужен короткий «Ключ API» (v3)".into(),
        );
    }

    let url = format!(
        "{BASE}/search/movie?api_key={}&query={}&language=ru-RU&include_adult=false",
        urlencoding_lite(key),
        urlencoding_lite(query)
    );

    let resp = http::get(proxy, &url).map_err(|e| format!("TMDB: {e}"))?;

    if resp.status() == 401 {
        return Err("TMDB: неверный API key".into());
    }
    if resp.status() >= 400 {
        return Err(format!("TMDB: HTTP {}", resp.status()));
    }

    let body: SearchResponse = resp
        .into_json()
        .map_err(|e| format!("TMDB: разбор JSON: {e}"))?;

    let hits = body
        .results
        .into_iter()
        .take(20)
        .filter_map(|m| {
            let title = m
                .title
                .filter(|t| !t.trim().is_empty())
                .or(m.original_title)
                .filter(|t| !t.trim().is_empty())?;
            let year = m
                .release_date
                .as_deref()
                .and_then(|d| d.get(0..4))
                .and_then(|y| y.parse().ok());
            let cover_url = m
                .poster_path
                .filter(|p| !p.is_empty())
                .map(|p| format!("{IMG}{p}"));
            Some(SearchHit {
                title,
                year,
                overview: m.overview.unwrap_or_default(),
                cover_url,
                platform: None,
                source_label: "TMDB".into(),
                external_id: m.id.map(|id| id.to_string()),
            })
        })
        .collect();

    Ok(hits)
}

/// Minimal percent-encoding for query strings (UTF-8 safe).
pub(crate) fn urlencoding_lite(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
