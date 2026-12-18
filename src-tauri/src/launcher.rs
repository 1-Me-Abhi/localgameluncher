use crate::commands::{expand_tilde, save_library};
use crate::models::{
    AppState, DependencyStatus, GameExitedEvent, GameLogEvent, GameStartedEvent, RunningProcess,
};
use chrono::Utc;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::{oneshot, Mutex};

pub fn command_exists(bin_name: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var).any(|dir| {
        let candidate = dir.join(bin_name);
        candidate.is_file()
    })
}

fn resolve_logs_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("local-proton")
        .join("logs")
}

async fn stream_pipe<R>(
    reader: R,
    stream_name: &'static str,
    game_id: String,
    app: AppHandle,
    log_file: Arc<Mutex<tokio::fs::File>>,
) where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let timestamp = Utc::now().format("%H:%M:%S").to_string();
        let formatted = format!("[{timestamp}] [{stream_name}] {line}\n");
        {
            let mut file = log_file.lock().await;
            let _ = file.write_all(formatted.as_bytes()).await;
        }
        let _ = app.emit(
            "game-log",
            GameLogEvent {
                game_id: game_id.clone(),
                stream: stream_name.to_string(),
                line,
                timestamp,
            },
        );
    }
}

#[tauri::command]
pub async fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<u32, String> {
    if !command_exists("umu-run") {
        return Err(
            "umu-run was not found in $PATH. Install umu-launcher (>= 1.4.x) to launch games."
                .to_string(),
        );
    }

    {
        let running = state.running_processes.lock().await;
        if running.contains_key(&game_id) {
            return Err("Game is already running.".to_string());
        }
    }

    let game = {
        let library = state.library.lock().await;
        library
            .games
            .iter()
            .find(|g| g.id == game_id)
            .cloned()
            .ok_or_else(|| format!("Game not found: {game_id}"))?
    };

    let prefix_path = expand_tilde(&game.prefix_path);
    tokio::fs::create_dir_all(&prefix_path)
        .await
        .map_err(|e| format!("Failed to create prefix directory: {e}"))?;

    let logs_dir = resolve_logs_dir();
    tokio::fs::create_dir_all(&logs_dir)
        .await
        .map_err(|e| format!("Failed to create logs directory: {e}"))?;

    let log_path = logs_dir.join(format!("{}.log", game.id));
    let mut file = tokio::fs::File::create(&log_path)
        .await
        .map_err(|e| format!("Failed to create log file: {e}"))?;

    let use_gamemode = game.enable_game_mode && command_exists("gamemoderun");
    let header = format!(
        "=== LocalProton Session ({}) ===\nTitle: {}\nExe: {}\nWorkingDir: {}\nPrefix: {}\nProton: {}\nGameMode: {}\n\n",
        Utc::now().to_rfc3339(),
        game.title,
        game.exe_path,
        game.working_dir,
        prefix_path.to_string_lossy(),
        game.proton_path,
        use_gamemode
    );
    let _ = file.write_all(header.as_bytes()).await;
    let log_file = Arc::new(Mutex::new(file));

    let mut cmd = if use_gamemode {
        let mut c = Command::new("gamemoderun");
        c.arg("umu-run");
        c
    } else {
        Command::new("umu-run")
    };

    cmd.arg(&game.exe_path)
        .args(&game.launch_args)
        .current_dir(&game.working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("WINEPREFIX", prefix_path.to_string_lossy().as_ref())
        .env("PROTONPATH", &game.proton_path)
        .env(
            "GAMEID",
            if game.umu_game_id.trim().is_empty() {
                "umu-default"
            } else {
                &game.umu_game_id
            },
        )
        .env("STORE", "none");

    if game.enable_mango_hud {
        cmd.env("MANGOHUD", "1");
    }
    if !game.enable_esync {
        cmd.env("PROTON_NO_ESYNC", "1");
    }
    if !game.enable_fsync {
        cmd.env("PROTON_NO_FSYNC", "1");
    }
    for (k, v) in &game.env_vars {
        cmd.env(k, v);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn umu-run: {e}"))?;

    let pid = child.id().unwrap_or(0);
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let (stop_tx, mut stop_rx) = oneshot::channel::<()>();
    {
        let mut running = state.running_processes.lock().await;
        running.insert(
            game.id.clone(),
            RunningProcess {
                pid,
                stop_tx: Some(stop_tx),
            },
        );
    }

    let _ = app.emit(
        "game-started",
        GameStartedEvent {
            game_id: game.id.clone(),
            pid,
        },
    );

    let app_handle = app.clone();
    let tracked_id = game.id.clone();
    let start_time = Instant::now();

    tauri::async_runtime::spawn(async move {
        let stdout_task = stdout.map(|out| {
            tauri::async_runtime::spawn(stream_pipe(
                out,
                "stdout",
                tracked_id.clone(),
                app_handle.clone(),
                Arc::clone(&log_file),
            ))
        });

        let stderr_task = stderr.map(|err| {
            tauri::async_runtime::spawn(stream_pipe(
                err,
                "stderr",
                tracked_id.clone(),
                app_handle.clone(),
                Arc::clone(&log_file),
            ))
        });

        let status = tokio::select! {
            res = child.wait() => res.ok(),
            _ = &mut stop_rx => {
                if pid > 0 {
                    let _ = Command::new("kill")
                        .args(["-TERM", &pid.to_string()])
                        .status()
                        .await;
                }
                match tokio::time::timeout(Duration::from_secs(3), child.wait()).await {
                    Ok(res) => res.ok(),
                    Err(_) => {
                        let _ = child.kill().await;
                        child.wait().await.ok()
                    }
                }
            }
        };

        if let Some(t) = stdout_task {
            let _ = t.await;
        }
        if let Some(t) = stderr_task {
            let _ = t.await;
        }

        let duration_seconds = start_time.elapsed().as_secs();
        let exit_code = status.and_then(|s| s.code());

        let app_state = app_handle.state::<AppState>();
        {
            let mut running = app_state.running_processes.lock().await;
            running.remove(&tracked_id);
        }

        {
            let mut library = app_state.library.lock().await;
            if let Some(g) = library.games.iter_mut().find(|g| g.id == tracked_id) {
                g.total_playtime_seconds = g.total_playtime_seconds.saturating_add(duration_seconds);
                g.last_played_at = Some(Utc::now().to_rfc3339());
            }
            let _ = save_library(&app_state.library_path, &library).await;
        }

        let _ = app_handle.emit(
            "game-exited",
            GameExitedEvent {
                game_id: tracked_id,
                exit_code,
                duration_seconds,
            },
        );
    });

    Ok(pid)
}

#[tauri::command]
pub async fn stop_game(state: State<'_, AppState>, game_id: String) -> Result<(), String> {
    let mut running = state.running_processes.lock().await;
    let proc_entry = running
        .get_mut(&game_id)
        .ok_or_else(|| "Game is not currently running.".to_string())?;

    if let Some(tx) = proc_entry.stop_tx.take() {
        let _ = tx.send(());
    } else if proc_entry.pid > 0 {
        let _ = Command::new("kill")
            .args(["-KILL", &proc_entry.pid.to_string()])
            .status()
            .await;
    }

    Ok(())
}

#[tauri::command]
pub async fn get_running_games(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let running = state.running_processes.lock().await;
    Ok(running.keys().cloned().collect())
}

#[tauri::command]
pub async fn get_game_logs(game_id: String) -> Result<String, String> {
    let log_path = resolve_logs_dir().join(format!("{game_id}.log"));
    if !log_path.exists() {
        return Ok(String::new());
    }
    tokio::fs::read_to_string(&log_path)
        .await
        .map_err(|e| format!("Failed to read log file: {e}"))
}

#[tauri::command]
pub async fn run_winetricks(state: State<'_, AppState>, game_id: String) -> Result<(), String> {
    if !command_exists("umu-run") {
        return Err("umu-run was not found in $PATH.".to_string());
    }

    let game = {
        let library = state.library.lock().await;
        library
            .games
            .iter()
            .find(|g| g.id == game_id)
            .cloned()
            .ok_or_else(|| format!("Game not found: {game_id}"))?
    };

    let prefix_path = expand_tilde(&game.prefix_path);
    tokio::fs::create_dir_all(&prefix_path)
        .await
        .map_err(|e| format!("Failed to create prefix directory: {e}"))?;

    Command::new("umu-run")
        .arg("winetricks")
        .env("WINEPREFIX", prefix_path.to_string_lossy().as_ref())
        .env("PROTONPATH", &game.proton_path)
        .env(
            "GAMEID",
            if game.umu_game_id.trim().is_empty() {
                "umu-default"
            } else {
                &game.umu_game_id
            },
        )
        .env("STORE", "none")
        .spawn()
        .map_err(|e| format!("Failed to launch winetricks via umu-run: {e}"))?;

    Ok(())
}

#[tauri::command]
pub fn check_dependencies() -> DependencyStatus {
    DependencyStatus {
        umu_run: command_exists("umu-run"),
        gamemoderun: command_exists("gamemoderun"),
        mangohud: command_exists("mangohud"),
        winetricks: command_exists("winetricks"),
        box64: command_exists("box64"),
        fex: command_exists("FEXInterpreter") || command_exists("FEXBash"),
    }
}
