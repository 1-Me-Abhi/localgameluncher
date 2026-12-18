<script lang="ts">
  import { RefreshCw, Terminal, Trash2 } from "@lucide/svelte";
  import { api } from "../api";
  import type { Game, GameLogEvent } from "../types";

  interface Props {
    games: Game[];
    liveLogs: Record<string, GameLogEvent[]>;
    selectedGameId: string | null;
    onSelectGame: (gameId: string) => void;
    onClearLiveLogs: (gameId: string) => void;
  }

  let {
    games,
    liveLogs,
    selectedGameId,
    onSelectGame,
    onClearLiveLogs,
  }: Props = $props();

  let savedLogText = $state("");
  let loadingFile = $state(false);
  let logContainer: HTMLDivElement | undefined = $state();

  let activeGameId = $derived(selectedGameId ?? games[0]?.id ?? null);
  let currentLiveLines = $derived(
    activeGameId ? (liveLogs[activeGameId] ?? []) : []
  );

  async function loadSavedLog(gameId: string) {
    loadingFile = true;
    try {
      savedLogText = await api.getGameLogs(gameId);
    } catch (err) {
      savedLogText = `Failed to read log file: ${String(err)}`;
    } finally {
      loadingFile = false;
    }
  }

  $effect(() => {
    if (activeGameId) {
      loadSavedLog(activeGameId);
    } else {
      savedLogText = "";
    }
  });

  $effect(() => {
    // Scroll to bottom when new live lines arrive
    if (currentLiveLines.length > 0 && logContainer) {
      logContainer.scrollTop = logContainer.scrollHeight;
    }
  });
</script>

<div class="flex h-full flex-col">
  <header class="flex flex-wrap items-center justify-between gap-4 border-b border-[#262b36] px-6 py-4">
    <div class="flex items-center gap-2.5">
      <Terminal class="h-5 w-5 text-blue-400" />
      <div>
        <h1 class="text-xl font-semibold text-white">Logs</h1>
        <p class="text-xs text-slate-400">
          Live stdout/stderr stream &amp; last session output
        </p>
      </div>
    </div>

    <div class="flex items-center gap-2">
      {#if games.length > 0}
        <select
          value={activeGameId ?? ""}
          onchange={(e) => onSelectGame((e.target as HTMLSelectElement).value)}
          class="cursor-pointer rounded-lg border border-[#262b36] bg-[#181b21] px-3 py-2 text-sm text-slate-200 outline-none focus:border-blue-500"
        >
          {#each games as game (game.id)}
            <option value={game.id}>{game.title}</option>
          {/each}
        </select>

        {#if activeGameId}
          <button
            type="button"
            onclick={() => loadSavedLog(activeGameId)}
            disabled={loadingFile}
            title="Reload log file from disk"
            class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#181b21] px-3 py-2 text-xs font-medium text-slate-300 transition hover:bg-[#262b36] hover:text-white"
          >
            <RefreshCw class="h-3.5 w-3.5 {loadingFile ? 'animate-spin' : ''}" />
            Reload
          </button>
          <button
            type="button"
            onclick={() => {
              onClearLiveLogs(activeGameId);
              savedLogText = "";
            }}
            class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#181b21] px-3 py-2 text-xs font-medium text-slate-300 transition hover:bg-[#262b36] hover:text-white"
          >
            <Trash2 class="h-3.5 w-3.5" />
            Clear View
          </button>
        {/if}
      {/if}
    </div>
  </header>

  <div
    bind:this={logContainer}
    class="flex-1 overflow-y-auto bg-[#0b0d11] p-5 font-mono text-xs leading-relaxed"
  >
    {#if !activeGameId}
      <div class="flex h-full items-center justify-center text-slate-500">
        Add a game to view its launch logs.
      </div>
    {:else if currentLiveLines.length > 0}
      <div class="space-y-0.5">
        {#each currentLiveLines as entry, idx (idx)}
          <div class="flex gap-2 break-all">
            <span class="shrink-0 text-slate-500">[{entry.timestamp}]</span>
            <span
              class="shrink-0 {entry.stream === 'stderr'
                ? 'text-amber-400'
                : 'text-blue-400'}"
            >
              [{entry.stream}]
            </span>
            <span class={entry.stream === "stderr" ? "text-amber-200" : "text-slate-200"}>
              {entry.line}
            </span>
          </div>
        {/each}
      </div>
    {:else if savedLogText}
      <pre class="whitespace-pre-wrap break-all text-slate-300">{savedLogText}</pre>
    {:else}
      <div class="flex h-full items-center justify-center text-slate-500">
        No logs recorded for this game yet. Launch the game to stream output here.
      </div>
    {/if}
  </div>
</div>
