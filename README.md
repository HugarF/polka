# Media Rater

Минималистичное десктоп-приложение на **Rust + egui/eframe** для оценки фильмов и игр.

## Возможности (v0.1)

- Вкладки **Фильмы** / **Игры**
- Галерея карточек: обложка · название · итоговая оценка
- Фильтры слева: статус, диапазон оценки, год, сортировка
- Поиск по названию / описанию / тегам
- Детальный редактор: 10 встроенных критериев (0–10), кастомные поля «в один клик»
- Описание, заметки, теги, статус, год, избранное
- Обложки: файл или URL (локальный кэш с ресайзом)
- Автосохранение в `~/.local/share/media-rater/`
- Горячие клавиши: `Esc` назад, `Ctrl+N` новая запись, `Ctrl+S` сохранить
- Тёмная минималистичная тема

## Запуск

### NixOS (важно)

На NixOS `cargo build` собирает бинарник, который **не видит** системные `libX11`, `libXcursor`, GL и т.д.  
Это не баг приложения — так устроен Nix (нет `/usr/lib` в дефолтном пути).

**Самый простой способ:**

```bash
cd ~/Projects/media-rater
cargo build --release
./run.sh
# или:
steam-run ./target/release/media-rater
```

`steam-run` уже есть в системе и подставляет FHS с X11/GL.

Альтернативы:

```bash
# nix-shell с dev-библиотеками
nix-shell -p pkg-config xorg.libX11 xorg.libXcursor xorg.libXrandr xorg.libXi libxkbcommon libGL wayland --run 'cargo run --release'

# или nix-ld (если включён в configuration.nix) — тогда cargo run работает «как обычно»
```

### Другие дистрибутивы

```bash
cargo run --release
# пакеты: libx11 libxcursor libxi libxrandr libxkbcommon libgl (названия зависят от дистра)
```

## Данные

```
~/.local/share/media-rater/
  library.json    # библиотека
  settings.json   # настройки (API keys, autosave…)
  covers/         # обложки
```

### API: обложки и метаданные

В карточке записи: **🔍 Найти** или **API…** у обложки.

| Тип | Сервис | Что подтягивается |
|-----|--------|-------------------|
| Фильмы | [TMDB](https://www.themoviedb.org/settings/api) | название, год, описание (ru), постер |
| Игры | [RAWG](https://rawg.io/apidocs) | название, год, платформы, обложка, описание |

1. Зарегистрируйся (бесплатно) → получи API key  
2. **⚙ Настройки** → вставь ключ(и) → Сохранить  
3. Открой запись → **Найти** → выбери результат  

Ключи лежат только в `~/.local/share/media-rater/settings.json`.

## Сборка

```bash
cargo build --release
# бинарник: target/release/media-rater
```

## Стек

eframe / egui 0.35 · serde_json · rfd · image · ureq · directories
