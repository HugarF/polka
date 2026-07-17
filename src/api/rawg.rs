use serde::Deserialize;

use super::SearchHit;
use crate::http;

const BASE: &str = "https://api.rawg.io/api";

#[derive(Debug, Deserialize)]
struct SearchResponse {
    results: Vec<GameResult>,
}

#[derive(Debug, Deserialize)]
struct GameResult {
    id: Option<u64>,
    name: Option<String>,
    released: Option<String>,
    background_image: Option<String>,
    platforms: Option<Vec<PlatformWrap>>,
}

#[derive(Debug, Deserialize)]
struct PlatformWrap {
    platform: Option<Platform>,
}

#[derive(Debug, Deserialize)]
struct Platform {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GameDetails {
    description_raw: Option<String>,
    description: Option<String>,
}

pub fn search_games(query: &str, api_key: &str, proxy: &str) -> Result<Vec<SearchHit>, String> {
    let url = format!(
        "{BASE}/games?key={}&search={}&page_size=20",
        encode(api_key),
        encode(query)
    );

    let resp = http::get(proxy, &url).map_err(|e| format!("RAWG: {e}"))?;

    if resp.status() == 401 {
        return Err("RAWG: неверный API key".into());
    }
    if resp.status() >= 400 {
        return Err(format!("RAWG: HTTP {}", resp.status()));
    }

    let body: SearchResponse = resp
        .into_json()
        .map_err(|e| format!("RAWG: разбор JSON: {e}"))?;

    let hits = body
        .results
        .into_iter()
        .filter_map(|g| {
            let title = g.name.filter(|t| !t.trim().is_empty())?;
            let year = g
                .released
                .as_deref()
                .and_then(|d| d.get(0..4))
                .and_then(|y| y.parse().ok());
            let cover_url = g.background_image.filter(|u| !u.is_empty());
            let platform = g.platforms.and_then(|list| {
                let names: Vec<String> = list
                    .into_iter()
                    .filter_map(|w| w.platform.and_then(|p| p.name))
                    .take(4)
                    .collect();
                if names.is_empty() {
                    None
                } else {
                    Some(names.join(", "))
                }
            });
            Some(SearchHit {
                title,
                year,
                overview: String::new(),
                cover_url,
                platform,
                source_label: "RAWG".into(),
                external_id: g.id.map(|id| id.to_string()),
            })
        })
        .collect();

    Ok(hits)
}

pub fn fetch_description(game_id: &str, api_key: &str, proxy: &str) -> Option<String> {
    let url = format!("{BASE}/games/{game_id}?key={}", encode(api_key));
    let resp = http::get(proxy, &url).ok()?;
    if resp.status() >= 400 {
        return None;
    }
    let body: GameDetails = resp.into_json().ok()?;
    body.description_raw
        .filter(|s| !s.trim().is_empty())
        .or_else(|| body.description.filter(|s| !s.trim().is_empty()))
        .map(|s| strip_html_lite(&s))
}

fn strip_html_lite(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn encode(s: &str) -> String {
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
