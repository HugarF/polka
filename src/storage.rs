use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use image::imageops::FilterType;
use uuid::Uuid;

use crate::model::{Library, Settings};

const MAX_COVER_EDGE: u32 = 512;

pub struct Paths {
    pub data_dir: PathBuf,
    pub library: PathBuf,
    pub settings: PathBuf,
    pub covers: PathBuf,
}

impl Paths {
    pub fn resolve() -> Result<Self, String> {
        let proj = ProjectDirs::from("app", "Polka", "polka")
            .ok_or_else(|| "Не удалось определить каталог данных".to_string())?;
        let data_dir = proj.data_dir().to_path_buf();

        // One-time move from old app id (media-rater → polka)
        if !data_dir.exists() {
            if let Some(old) = ProjectDirs::from("app", "MediaRater", "media-rater") {
                let old_dir = old.data_dir();
                if old_dir.exists() {
                    if let Some(parent) = data_dir.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    if fs::rename(old_dir, &data_dir).is_err() {
                        // rename across devices may fail — leave old, use new empty
                    }
                }
            }
        }

        Ok(Self {
            library: data_dir.join("library.json"),
            settings: data_dir.join("settings.json"),
            covers: data_dir.join("covers"),
            data_dir,
        })
    }

    pub fn ensure_dirs(&self) -> Result<(), String> {
        fs::create_dir_all(&self.data_dir).map_err(|e| format!("mkdir data: {e}"))?;
        fs::create_dir_all(&self.covers).map_err(|e| format!("mkdir covers: {e}"))?;
        Ok(())
    }

    pub fn cover_abs(&self, rel: &str) -> PathBuf {
        self.covers.join(rel)
    }
}

pub fn load_library(paths: &Paths) -> Result<Library, String> {
    if !paths.library.exists() {
        return Ok(Library::default());
    }
    let text = fs::read_to_string(&paths.library).map_err(|e| format!("чтение library: {e}"))?;
    let mut lib: Library =
        serde_json::from_str(&text).map_err(|e| format!("парсинг library: {e}"))?;
    lib.migrate_if_needed();
    Ok(lib)
}

pub fn save_library(paths: &Paths, library: &Library) -> Result<(), String> {
    paths.ensure_dirs()?;
    let json =
        serde_json::to_string_pretty(library).map_err(|e| format!("сериализация library: {e}"))?;
    atomic_write(&paths.library, json.as_bytes())
}

pub fn load_settings(paths: &Paths) -> Result<Settings, String> {
    if !paths.settings.exists() {
        return Ok(Settings::default());
    }
    let text = fs::read_to_string(&paths.settings).map_err(|e| format!("чтение settings: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("парсинг settings: {e}"))
}

pub fn save_settings(paths: &Paths, settings: &Settings) -> Result<(), String> {
    paths.ensure_dirs()?;
    let json =
        serde_json::to_string_pretty(settings).map_err(|e| format!("сериализация settings: {e}"))?;
    atomic_write(&paths.settings, json.as_bytes())
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir parent: {e}"))?;
    }
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = fs::File::create(&tmp).map_err(|e| format!("create tmp: {e}"))?;
        f.write_all(data).map_err(|e| format!("write tmp: {e}"))?;
        f.sync_all().map_err(|e| format!("sync tmp: {e}"))?;
    }
    fs::rename(&tmp, path).map_err(|e| format!("rename: {e}"))?;
    Ok(())
}

/// Import cover from local file: resize and store as covers/{id}.jpg
pub fn import_cover_file(paths: &Paths, entry_id: Uuid, src: &Path) -> Result<String, String> {
    paths.ensure_dirs()?;
    let img = image::open(src).map_err(|e| format!("открытие изображения: {e}"))?;
    let img = resize_cover(img);
    let rel = format!("{entry_id}.jpg");
    let dest = paths.cover_abs(&rel);
    img.save(&dest).map_err(|e| format!("сохранение обложки: {e}"))?;
    Ok(rel)
}

/// Download cover from URL and store. `proxy` — same as settings.http_proxy.
pub fn import_cover_url(
    paths: &Paths,
    entry_id: Uuid,
    url: &str,
    proxy: &str,
) -> Result<String, String> {
    paths.ensure_dirs()?;
    let resp = crate::http::get_bytes(proxy, url).map_err(|e| format!("загрузка URL: {e}"))?;
    let mut bytes = Vec::new();
    resp.into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("чтение ответа: {e}"))?;
    if bytes.is_empty() {
        return Err("пустой ответ".into());
    }
    let img = image::load_from_memory(&bytes).map_err(|e| format!("декод изображения: {e}"))?;
    let img = resize_cover(img);
    let rel = format!("{entry_id}.jpg");
    let dest = paths.cover_abs(&rel);
    img.save(&dest).map_err(|e| format!("сохранение обложки: {e}"))?;
    Ok(rel)
}

pub fn remove_cover_file(paths: &Paths, rel: &str) {
    let p = paths.cover_abs(rel);
    let _ = fs::remove_file(p);
}

fn resize_cover(img: image::DynamicImage) -> image::DynamicImage {
    let (w, h) = (img.width(), img.height());
    if w <= MAX_COVER_EDGE && h <= MAX_COVER_EDGE {
        return img;
    }
    img.resize(MAX_COVER_EDGE, MAX_COVER_EDGE, FilterType::Triangle)
}
