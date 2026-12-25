use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_prefix_base_dir: String,
    pub default_proton_path: String,
    pub global_mango_hud: bool,
    pub global_game_mode: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        let default_prefix_base_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("~/.local/share"))
            .join("local-proton")
            .join("prefixes")
            .to_string_lossy()
            .to_string();

        Self {
            default_prefix_base_dir,
            default_proton_path: "GE-Proton".to_string(),
            global_mango_hud: false,
            global_game_mode: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub exe_path: String,
    pub working_dir: String,
    pub cover_image_path: Option<String>,
    pub prefix_path: String,
    pub proton_path: String,
    pub umu_game_id: String,
    #[serde(default)]
    pub launch_args: Vec<String>,
    #[serde(default)]
    pub env_vars: HashMap<String, String>,
    #[serde(default)]
    pub enable_mango_hud: bool,
    #[serde(default)]
    pub enable_game_mode: bool,
    #[serde(default = "default_true")]
    pub enable_esync: bool,
    #[serde(default = "default_true")]
    pub enable_fsync: bool,
    #[serde(default)]
    pub total_playtime_seconds: u64,
    pub last_played_at: Option<String>,
    pub added_at: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LibraryData {
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub games: Vec<Game>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddGameInput {
    pub title: String,
    pub exe_path: String,
    pub working_dir: Option<String>,
    pub cover_image_path: Option<String>,
    pub proton_path: Option<String>,
    pub umu_game_id: Option<String>,
    pub launch_args: Option<Vec<String>>,
    pub env_vars: Option<HashMap<String, String>>,
    pub enable_mango_hud: Option<bool>,
    pub enable_game_mode: Option<bool>,
    pub enable_esync: Option<bool>,
    pub enable_fsync: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtonVersion {
    pub name: String,
    pub path: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedExe {
    pub path: String,
    pub file_name: String,
    pub relative_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub arch: String,
    pub os: String,
    pub is_arm64: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OsThemeInfo {
    pub color_scheme: String,
    pub accent_color: Option<String>,
    pub background: Option<String>,
    pub foreground: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyStatus {
    pub umu_run: bool,
    pub gamemoderun: bool,
    pub mangohud: bool,
    pub winetricks: bool,
    pub box64: bool,
    pub fex: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStartedEvent {
    pub game_id: String,
    pub pid: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameExitedEvent {
    pub game_id: String,
    pub exit_code: Option<i32>,
    pub duration_seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameLogEvent {
    pub game_id: String,
    pub stream: String,
    pub line: String,
    pub timestamp: String,
}

pub struct RunningProcess {
    pub pid: u32,
    pub stop_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

pub struct AppState {
    pub library: Mutex<LibraryData>,
    pub library_path: PathBuf,
    pub running_processes: Mutex<HashMap<String, RunningProcess>>,
}
