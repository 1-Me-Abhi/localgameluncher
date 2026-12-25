<script lang="ts">
  import { onMount } from "svelte";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { Cpu, Gamepad2, Plus, Settings, Terminal } from "@lucide/svelte";
  import { api } from "./api";
  import AddGameModal from "./components/AddGameModal.svelte";
  import GameDetailsModal from "./components/GameDetailsModal.svelte";
  import LibraryView from "./components/LibraryView.svelte";
  import LogsView from "./components/LogsView.svelte";
  import SettingsView from "./components/SettingsView.svelte";
  import ToastContainer, { type ToastItem } from "./components/ToastContainer.svelte";
  import type {
    AppSettings,
    DependencyStatus,
    Game,
    GameExitedEvent,
    GameLogEvent,
    GameStartedEvent,
    LibraryData,
    NavTab,
    ProtonVersion,
    SystemInfo,
  } from "./types";

  let activeTab = $state<NavTab>("library");
  let library = $state<LibraryData | null>(null);
  let protonVersions = $state<ProtonVersion[]>([]);
  let systemInfo = $state<SystemInfo | null>(null);
  let dependencies = $state<DependencyStatus | null>(null);
  let isAddModalOpen = $state(false);
  let selectedGame = $state<Game | null>(null);
  let runningGameIds = $state(new Set<string>());
  let liveLogs = $state<Record<string, GameLogEvent[]>>({});
  let selectedLogGameId = $state<string | null>(null);
  let toasts = $state<ToastItem[]>([]);
  let nextToastId = 1;

  function pushToast(kind: ToastItem["kind"], message: string) {
    const id = nextToastId++;
    toasts = [...toasts, { id, kind, message }];
    setTimeout(() => {
      dismissToast(id);
    }, 4500);
  }

  function dismissToast(id: number) {
    toasts = toasts.filter((t) => t.id !== id);
  }

  async function refreshEnvironment() {
    const [protons, sys, deps] = await Promise.all([
      api.scanProtonVersions(),
      api.getSystemInfo(),
      api.checkDependencies(),
    ]);
    protonVersions = protons;
    systemInfo = sys;
    dependencies = deps;
  }

  onMount(() => {
    const unlisteners: UnlistenFn[] = [];

    (async () => {
      try {
        const [lib, running] = await Promise.all([
          api.getLibrary(),
          api.getRunningGames(),
          refreshEnvironment(),
        ]);
        library = lib;
        runningGameIds = new Set(running);
      } catch (err) {
        pushToast("error", `Failed to load initial state: ${String(err)}`);
      }

      unlisteners.push(
        await listen<GameStartedEvent>("game-started", (event) => {
          const next = new Set(runningGameIds);
          next.add(event.payload.gameId);
          runningGameIds = next;
          selectedLogGameId = event.payload.gameId;
          liveLogs = { ...liveLogs, [event.payload.gameId]: [] };
          const title =
            library?.games.find((g) => g.id === event.payload.gameId)?.title ?? "Game";
          pushToast("info", `Launched ${title} (PID ${event.payload.pid})`);
        }),
        await listen<GameExitedEvent>("game-exited", async (event) => {
          const next = new Set(runningGameIds);
          next.delete(event.payload.gameId);
          runningGameIds = next;
          const title =
            library?.games.find((g) => g.id === event.payload.gameId)?.title ?? "Game";
          pushToast(
            "success",
            `${title} exited (${event.payload.durationSeconds}s session)`
          );
          try {
            const refreshed = await api.getLibrary();
            library = refreshed;
            if (selectedGame?.id === event.payload.gameId) {
              selectedGame =
                refreshed.games.find((g) => g.id === event.payload.gameId) ?? null;
            }
          } catch {
            // ignore refresh failure
          }
        }),
        await listen<GameLogEvent>("game-log", (event) => {
          const gid = event.payload.gameId;
          const existing = liveLogs[gid] ?? [];
          const updated =
            existing.length >= 2000
              ? [...existing.slice(-1500), event.payload]
              : [...existing, event.payload];
          liveLogs = { ...liveLogs, [gid]: updated };
        })
      );
    })();

    return () => {
      for (const unlisten of unlisteners) {
        unlisten();
      }
    };
  });

  function handleGameAdded(game: Game) {
    if (library) {
      library = { ...library, games: [...library.games, game] };
    }
    pushToast("success", `Added "${game.title}" to library`);
  }

  function handleGameUpdated(updated: Game) {
    if (library) {
      library = {
        ...library,
        games: library.games.map((g) => (g.id === updated.id ? updated : g)),
      };
    }
    if (selectedGame?.id === updated.id) {
      selectedGame = updated;
    }
  }

  function handleGameRemoved(gameId: string) {
    const removedTitle =
      library?.games.find((g) => g.id === gameId)?.title ?? "Game";
    if (library) {
      library = {
        ...library,
        games: library.games.filter((g) => g.id !== gameId),
      };
    }
    if (selectedGame?.id === gameId) {
      selectedGame = null;
    }
    pushToast("info", `Removed "${removedTitle}" from library`);
  }

  function handleSettingsSaved(settings: AppSettings) {
    if (library) {
      library = { ...library, settings };
    }
  }

  async function handlePlayGame(game: Game) {
    try {
      await api.launchGame(game.id);
    } catch (err) {
      pushToast("error", String(err));
    }
  }

  async function handleStopGame(game: Game) {
    try {
      await api.stopGame(game.id);
      pushToast("info", `Stopping ${game.title}...`);
    } catch (err) {
      pushToast("error", String(err));
    }
  }

  function handleClearLiveLogs(gameId: string) {
    liveLogs = { ...liveLogs, [gameId]: [] };
  }
</script>

<div class="flex h-screen w-screen overflow-hidden bg-[#0f1115] text-slate-100">
  <aside class="flex w-60 shrink-0 flex-col border-r border-[#262b36] bg-[#181b21]">
    <div class="flex items-center justify-between border-b border-[#262b36] px-5 py-4">
      <div class="flex items-center gap-2.5">
        <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-blue-600 text-white">
          <Gamepad2 class="h-4 w-4" />
        </div>
        <span class="text-base font-bold tracking-tight text-white">
          LocalProton
        </span>
      </div>
      {#if systemInfo?.isArm64}
        <span class="rounded bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-emerald-400">
          ARM64
        </span>
      {/if}
    </div>

    <div class="p-4">
      <button
        type="button"
        onclick={() => (isAddModalOpen = true)}
        class="flex w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-blue-600 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-blue-500"
      >
        <Plus class="h-4 w-4" />
        Add Game
      </button>
    </div>

    <nav class="flex-1 space-y-1 px-3">
      <button
        type="button"
        onclick={() => (activeTab = "library")}
        class="flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition {activeTab === 'library'
          ? 'bg-[#262b36] text-white'
          : 'text-slate-400 hover:bg-[#1f242d] hover:text-slate-200'}"
      >
        <Gamepad2 class="h-4 w-4" />
        Library
      </button>
      <button
        type="button"
        onclick={() => (activeTab = "logs")}
        class="flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition {activeTab === 'logs'
          ? 'bg-[#262b36] text-white'
          : 'text-slate-400 hover:bg-[#1f242d] hover:text-slate-200'}"
      >
        <Terminal class="h-4 w-4" />
        Logs
      </button>
      <button
        type="button"
        onclick={() => (activeTab = "settings")}
        class="flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition {activeTab === 'settings'
          ? 'bg-[#262b36] text-white'
          : 'text-slate-400 hover:bg-[#1f242d] hover:text-slate-200'}"
      >
        <Settings class="h-4 w-4" />
        Settings
      </button>
    </nav>

    <div class="border-t border-[#262b36] px-4 py-3 text-xs text-slate-400">
      <div class="flex items-center gap-2">
        <Cpu class="h-3.5 w-3.5 text-slate-500" />
        <span>
          {systemInfo ? `${systemInfo.os} / ${systemInfo.arch}` : "Detecting host..."}
        </span>
      </div>
    </div>
  </aside>

  <main class="relative flex flex-1 flex-col overflow-hidden">
    {#if activeTab === "library"}
      <LibraryView
        games={library?.games ?? []}
        {runningGameIds}
        onAddGame={() => (isAddModalOpen = true)}
        onPlayGame={handlePlayGame}
        onStopGame={handleStopGame}
        onOpenDetails={(game) => (selectedGame = game)}
      />
    {:else if activeTab === "logs"}
      <LogsView
        games={library?.games ?? []}
        {liveLogs}
        selectedGameId={selectedLogGameId}
        onSelectGame={(id) => (selectedLogGameId = id)}
        onClearLiveLogs={handleClearLiveLogs}
      />
    {:else if activeTab === "settings" && library}
      <SettingsView
        settings={library.settings}
        {protonVersions}
        {dependencies}
        {systemInfo}
        onSettingsSaved={handleSettingsSaved}
        onRefreshEnvironment={refreshEnvironment}
      />
    {/if}
  </main>

  <AddGameModal
    isOpen={isAddModalOpen}
    defaultProtonPath={library?.settings.defaultProtonPath ?? "GE-Proton"}
    {protonVersions}
    onClose={() => (isAddModalOpen = false)}
    onGameAdded={handleGameAdded}
  />

  <GameDetailsModal
    game={selectedGame}
    isRunning={selectedGame ? runningGameIds.has(selectedGame.id) : false}
    {protonVersions}
    onClose={() => (selectedGame = null)}
    onPlay={handlePlayGame}
    onStop={handleStopGame}
    onGameUpdated={handleGameUpdated}
    onGameRemoved={handleGameRemoved}
  />

  <ToastContainer {toasts} onDismiss={dismissToast} />
</div>
