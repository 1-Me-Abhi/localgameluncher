import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type {
  AddGameInput,
  AppSettings,
  DependencyStatus,
  Game,
  LibraryData,
  OsThemeInfo,
  ProtonVersion,
  ScannedExe,
  SystemInfo,
} from "./types";

export const api = {
  getLibrary: () => invoke<LibraryData>("get_library"),
  updateSettings: (settings: AppSettings) =>
    invoke<AppSettings>("update_settings", { settings }),
  addGame: (input: AddGameInput) => invoke<Game>("add_game", { input }),
  updateGame: (game: Game) => invoke<Game>("update_game", { game }),
  removeGame: (id: string) => invoke<void>("remove_game", { id }),
  scanProtonVersions: () => invoke<ProtonVersion[]>("scan_proton_versions"),
  scanExeFiles: (dirPath: string) =>
    invoke<ScannedExe[]>("scan_exe_files", { dirPath }),
  saveCoverImage: (gameId: string, source: string) =>
    invoke<string>("save_cover_image", { gameId, source }),
  getSystemInfo: () => invoke<SystemInfo>("get_system_info"),
  launchGame: (gameId: string) => invoke<number>("launch_game", { gameId }),
  stopGame: (gameId: string) => invoke<void>("stop_game", { gameId }),
  getRunningGames: () => invoke<string[]>("get_running_games"),
  getGameLogs: (gameId: string) => invoke<string>("get_game_logs", { gameId }),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
  deletePrefix: (gameId: string) => invoke<void>("delete_prefix", { gameId }),
  runWinetricks: (gameId: string) => invoke<void>("run_winetricks", { gameId }),
  checkDependencies: () => invoke<DependencyStatus>("check_dependencies"),
  getOsTheme: () => invoke<OsThemeInfo>("get_os_theme"),
};

export function resolveCoverSrc(coverImagePath: string | null): string | null {
  if (!coverImagePath) return null;
  if (
    coverImagePath.startsWith("http://") ||
    coverImagePath.startsWith("https://") ||
    coverImagePath.startsWith("data:")
  ) {
    return coverImagePath;
  }
  return convertFileSrc(coverImagePath);
}
