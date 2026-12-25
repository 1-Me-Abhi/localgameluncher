export interface AppSettings {
  defaultPrefixBaseDir: string;
  defaultProtonPath: string;
  globalMangoHud: boolean;
  globalGameMode: boolean;
}

export interface Game {
  id: string;
  title: string;
  exePath: string;
  workingDir: string;
  coverImagePath: string | null;
  prefixPath: string;
  protonPath: string;
  umuGameId: string;
  launchArgs: string[];
  envVars: Record<string, string>;
  enableMangoHud: boolean;
  enableGameMode: boolean;
  enableEsync: boolean;
  enableFsync: boolean;
  totalPlaytimeSeconds: number;
  lastPlayedAt: string | null;
  addedAt: string;
}

export interface LibraryData {
  settings: AppSettings;
  games: Game[];
}

export interface AddGameInput {
  title: string;
  exePath: string;
  workingDir?: string;
  coverImagePath?: string | null;
  protonPath?: string;
  umuGameId?: string;
  launchArgs?: string[];
  envVars?: Record<string, string>;
  enableMangoHud?: boolean;
  enableGameMode?: boolean;
  enableEsync?: boolean;
  enableFsync?: boolean;
}

export interface ProtonVersion {
  name: string;
  path: string;
  source: string;
}

export interface ScannedExe {
  path: string;
  fileName: string;
  relativePath: string;
}

export interface SystemInfo {
  arch: string;
  os: string;
  isArm64: boolean;
}

export interface DependencyStatus {
  umuRun: boolean;
  gamemoderun: boolean;
  mangohud: boolean;
  winetricks: boolean;
  box64: boolean;
  fex: boolean;
}

export interface OsThemeInfo {
  colorScheme: "dark" | "light" | "system" | string;
  accentColor: string | null;
  background: string | null;
  foreground: string | null;
}

export interface GameStartedEvent {
  gameId: string;
  pid: number;
}

export interface GameExitedEvent {
  gameId: string;
  exitCode: number | null;
  durationSeconds: number;
}

export interface GameLogEvent {
  gameId: string;
  stream: "stdout" | "stderr" | string;
  line: string;
  timestamp: string;
}

export type SortOption = "alphabetical" | "recentlyPlayed" | "mostPlayed";
export type NavTab = "library" | "logs" | "settings";
