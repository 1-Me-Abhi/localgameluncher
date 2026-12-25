use crate::models::{
    AddGameInput, AppSettings, AppState, Game, LibraryData, OsThemeInfo, ProtonVersion, ScannedExe,
    SystemInfo,
};
use chrono::Utc;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tauri::State;
use uuid::Uuid;

pub fn resolve_library_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("local-proton")
        .join("library.json")
}

pub fn expand_tilde(path_str: &str) -> PathBuf {
    if let Some(stripped) = path_str.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(stripped);
        }
    }
    PathBuf::from(path_str)
}

pub fn load_library_sync(path: &Path) -> LibraryData {
    if !path.exists() {
        return LibraryData::default();
    }
    match std::fs::read_to_string(path) {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
        Err(_) => LibraryData::default(),
    }
}

pub async fn save_library(path: &Path, data: &LibraryData) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("Failed to create config directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Failed to serialize library: {e}"))?;
    tokio::fs::write(path, json)
        .await
        .map_err(|e| format!("Failed to write library.json: {e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn get_library(state: State<'_, AppState>) -> Result<LibraryData, String> {
    let library = state.library.lock().await;
    Ok(library.clone())
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let mut library = state.library.lock().await;
    library.settings = settings.clone();
    save_library(&state.library_path, &library).await?;
    Ok(settings)
}

#[tauri::command]
pub async fn add_game(
    state: State<'_, AppState>,
    input: AddGameInput,
) -> Result<Game, String> {
    let mut library = state.library.lock().await;

    let id = Uuid::new_v4().to_string();
    let working_dir = input.working_dir.unwrap_or_else(|| {
        Path::new(&input.exe_path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    });

    let prefix_base = expand_tilde(&library.settings.default_prefix_base_dir);
    let prefix_path = prefix_base.join(&id).to_string_lossy().to_string();

    let game = Game {
        id,
        title: input.title,
        exe_path: input.exe_path,
        working_dir,
        cover_image_path: input.cover_image_path,
        prefix_path,
        proton_path: input
            .proton_path
            .unwrap_or_else(|| library.settings.default_proton_path.clone()),
        umu_game_id: input.umu_game_id.unwrap_or_else(|| "umu-default".to_string()),
        launch_args: input.launch_args.unwrap_or_default(),
        env_vars: input.env_vars.unwrap_or_default(),
        enable_mango_hud: input
            .enable_mango_hud
            .unwrap_or(library.settings.global_mango_hud),
        enable_game_mode: input
            .enable_game_mode
            .unwrap_or(library.settings.global_game_mode),
        enable_esync: input.enable_esync.unwrap_or(true),
        enable_fsync: input.enable_fsync.unwrap_or(true),
        total_playtime_seconds: 0,
        last_played_at: None,
        added_at: Utc::now().to_rfc3339(),
    };

    library.games.push(game.clone());
    save_library(&state.library_path, &library).await?;
    Ok(game)
}

#[tauri::command]
pub async fn update_game(state: State<'_, AppState>, game: Game) -> Result<Game, String> {
    let mut library = state.library.lock().await;
    let existing = library
        .games
        .iter_mut()
        .find(|g| g.id == game.id)
        .ok_or_else(|| format!("Game not found: {}", game.id))?;
    *existing = game.clone();
    save_library(&state.library_path, &library).await?;
    Ok(game)
}

#[tauri::command]
pub async fn remove_game(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut library = state.library.lock().await;
    let before = library.games.len();
    library.games.retain(|g| g.id != id);
    if library.games.len() == before {
        return Err(format!("Game not found: {id}"));
    }
    save_library(&state.library_path, &library).await?;
    Ok(())
}

#[tauri::command]
pub async fn scan_proton_versions() -> Result<Vec<ProtonVersion>, String> {
    let mut versions = vec![ProtonVersion {
        name: "GE-Proton (Auto / Latest via umu-run)".to_string(),
        path: "GE-Proton".to_string(),
        source: "umu-run".to_string(),
    }];

    let mut search_dirs: Vec<(PathBuf, &str)> = Vec::new();
    if let Some(home) = dirs::home_dir() {
        search_dirs.push((
            home.join(".steam/root/compatibilitytools.d"),
            "~/.steam/root/compatibilitytools.d",
        ));
        search_dirs.push((
            home.join(".local/share/Steam/compatibilitytools.d"),
            "~/.local/share/Steam/compatibilitytools.d",
        ));
    }
    search_dirs.push((
        PathBuf::from("/usr/share/steam/compatibilitytools.d"),
        "/usr/share/steam/compatibilitytools.d",
    ));

    let mut seen_paths = HashSet::new();

    for (dir, source_label) in search_dirs {
        if !dir.exists() {
            continue;
        }
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(e) => e,
            Err(_) => continue,
        };
        while let Ok(Some(entry)) = entries.next_entry().await {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let canonical = tokio::fs::canonicalize(&path)
                .await
                .unwrap_or_else(|_| path.clone());
            let canonical_str = canonical.to_string_lossy().to_string();
            if !seen_paths.insert(canonical_str) {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                versions.push(ProtonVersion {
                    name: name.to_string(),
                    path: path.to_string_lossy().to_string(),
                    source: source_label.to_string(),
                });
            }
        }
    }

    Ok(versions)
}

fn is_ignored_exe(file_name_lower: &str) -> bool {
    if file_name_lower == "dxsetup.exe" {
        return true;
    }
    if file_name_lower.starts_with("unins")
        || file_name_lower.starts_with("vcredist")
        || file_name_lower.starts_with("unitycrash")
        || file_name_lower.starts_with("ue4prereq")
        || file_name_lower.starts_with("launcher_updater")
    {
        return true;
    }
    if file_name_lower.contains("crashhandler")
        || file_name_lower.contains("crashpad")
        || file_name_lower.contains("crashreport")
        || file_name_lower.contains("redist")
    {
        return true;
    }
    false
}

#[tauri::command]
pub async fn scan_exe_files(dir_path: String) -> Result<Vec<ScannedExe>, String> {
    let root = PathBuf::from(&dir_path);
    if !root.is_dir() {
        return Err(format!("Not a directory: {dir_path}"));
    }

    let mut results = Vec::new();
    let mut queue: Vec<(PathBuf, usize)> = vec![(root.clone(), 0)];

    while let Some((current_dir, depth)) = queue.pop() {
        let mut entries = match tokio::fs::read_dir(&current_dir).await {
            Ok(e) => e,
            Err(_) => continue,
        };

        while let Ok(Some(entry)) = entries.next_entry().await {
            let path = entry.path();
            let file_type = match entry.file_type().await {
                Ok(ft) => ft,
                Err(_) => continue,
            };

            if file_type.is_dir() {
                if depth < 3 {
                    queue.push((path, depth + 1));
                }
                continue;
            }

            if !file_type.is_file() {
                continue;
            }

            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let lower = file_name.to_lowercase();
            if !lower.ends_with(".exe") || is_ignored_exe(&lower) {
                continue;
            }

            let relative_path = path
                .strip_prefix(&root)
                .unwrap_or(&path)
                .to_string_lossy()
                .to_string();

            results.push(ScannedExe {
                path: path.to_string_lossy().to_string(),
                file_name: file_name.to_string(),
                relative_path,
            });
        }
    }

    results.sort_by(|a, b| {
        let depth_a = a.relative_path.matches('/').count();
        let depth_b = b.relative_path.matches('/').count();
        depth_a
            .cmp(&depth_b)
            .then_with(|| a.relative_path.to_lowercase().cmp(&b.relative_path.to_lowercase()))
    });

    Ok(results)
}

#[tauri::command]
pub async fn save_cover_image(game_id: String, source: String) -> Result<String, String> {
    let covers_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("local-proton")
        .join("covers");
    tokio::fs::create_dir_all(&covers_dir)
        .await
        .map_err(|e| format!("Failed to create covers directory: {e}"))?;

    let trimmed = source.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let response = reqwest::get(trimmed)
            .await
            .map_err(|e| format!("Failed to download cover image: {e}"))?;
        if !response.status().is_success() {
            return Err(format!(
                "Cover download failed with HTTP {}",
                response.status()
            ));
        }

        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();

        let ext = if content_type.contains("png") || trimmed.to_lowercase().ends_with(".png") {
            "png"
        } else if content_type.contains("webp") || trimmed.to_lowercase().ends_with(".webp") {
            "webp"
        } else {
            "jpg"
        };

        let bytes = response
            .bytes()
            .await
            .map_err(|e| format!("Failed to read cover image bytes: {e}"))?;
        let dest = covers_dir.join(format!("{game_id}.{ext}"));
        tokio::fs::write(&dest, &bytes)
            .await
            .map_err(|e| format!("Failed to write cover image: {e}"))?;
        return Ok(dest.to_string_lossy().to_string());
    }

    let src_path = PathBuf::from(trimmed);
    if !src_path.is_file() {
        return Err(format!("Cover file not found: {trimmed}"));
    }
    let ext = src_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .filter(|e| matches!(e.as_str(), "png" | "jpg" | "jpeg" | "webp"))
        .unwrap_or_else(|| "jpg".to_string());

    let dest = covers_dir.join(format!("{game_id}.{ext}"));
    tokio::fs::copy(&src_path, &dest)
        .await
        .map_err(|e| format!("Failed to copy cover image: {e}"))?;
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn get_system_info() -> SystemInfo {
    let arch = std::env::consts::ARCH.to_string();
    SystemInfo {
        is_arm64: arch == "aarch64",
        arch,
        os: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
pub async fn open_folder(path: String) -> Result<(), String> {
    let target = expand_tilde(&path);
    if !target.exists() {
        return Err(format!("Folder does not exist: {}", target.display()));
    }
    tokio::process::Command::new("xdg-open")
        .arg(&target)
        .spawn()
        .map_err(|e| format!("Failed to open folder with xdg-open: {e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn delete_prefix(state: State<'_, AppState>, game_id: String) -> Result<(), String> {
    let prefix_path = {
        let library = state.library.lock().await;
        let game = library
            .games
            .iter()
            .find(|g| g.id == game_id)
            .ok_or_else(|| format!("Game not found: {game_id}"))?;
        expand_tilde(&game.prefix_path)
    };

    if !prefix_path.exists() {
        return Ok(());
    }

    tokio::fs::remove_dir_all(&prefix_path)
        .await
        .map_err(|e| format!("Failed to delete prefix directory: {e}"))?;
    Ok(())
}

fn map_gnome_accent_to_hex(name: &str) -> Option<String> {
    match name.trim().trim_matches('\'') {
        "blue" => Some("#2563eb".to_string()),
        "teal" => Some("#0d9488".to_string()),
        "green" => Some("#10b981".to_string()),
        "yellow" => Some("#eab308".to_string()),
        "orange" => Some("#f97316".to_string()),
        "red" => Some("#ef4444".to_string()),
        "pink" => Some("#ec4899".to_string()),
        "purple" => Some("#8b5cf6".to_string()),
        "slate" => Some("#64748b".to_string()),
        _ => None,
    }
}

fn extract_toml_hex(contents: &str, key: &str) -> Option<String> {
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == key {
                let val = v.trim().trim_matches('"').trim_matches('\'');
                if val.starts_with('#') && (val.len() == 7 || val.len() == 9) {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

#[tauri::command]
pub async fn get_os_theme() -> OsThemeInfo {
    let mut color_scheme = "system".to_string();
    let mut accent_color: Option<String> = None;
    let mut background: Option<String> = None;
    let mut foreground: Option<String> = None;

    if let Some(config_dir) = dirs::config_dir() {
        let omarchy_theme_dir = config_dir.join("omarchy/current/theme");
        if omarchy_theme_dir.join("light.mode").exists() {
            color_scheme = "light".to_string();
        }
        if let Ok(colors_toml) = tokio::fs::read_to_string(omarchy_theme_dir.join("colors.toml")).await {
            accent_color = extract_toml_hex(&colors_toml, "accent")
                .or_else(|| extract_toml_hex(&colors_toml, "color4"));
            background = extract_toml_hex(&colors_toml, "background");
            foreground = extract_toml_hex(&colors_toml, "foreground");
        }
    }

    if color_scheme == "system" {
        if let Ok(out) = tokio::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
            .await
        {
            let s = String::from_utf8_lossy(&out.stdout).to_lowercase();
            if s.contains("prefer-light") {
                color_scheme = "light".to_string();
            } else if s.contains("prefer-dark") {
                color_scheme = "dark".to_string();
            }
        }
    }

    if accent_color.is_none() {
        if let Ok(out) = tokio::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "accent-color"])
            .output()
            .await
        {
            let s = String::from_utf8_lossy(&out.stdout);
            accent_color = map_gnome_accent_to_hex(&s);
        }
    }

    OsThemeInfo {
        color_scheme,
        accent_color,
        background,
        foreground,
    }
}
