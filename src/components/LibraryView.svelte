<script lang="ts">
  import { ArrowUpDown, Gamepad2, Plus, Search } from "@lucide/svelte";
  import type { Game, SortOption } from "../types";
  import GameCard from "./GameCard.svelte";

  interface Props {
    games: Game[];
    runningGameIds: Set<string>;
    onAddGame: () => void;
    onPlayGame: (game: Game) => void;
    onStopGame: (game: Game) => void;
    onOpenDetails: (game: Game) => void;
  }

  let {
    games,
    runningGameIds,
    onAddGame,
    onPlayGame,
    onStopGame,
    onOpenDetails,
  }: Props = $props();

  let searchQuery = $state("");
  let sortBy = $state<SortOption>("alphabetical");
  let searchInput: HTMLInputElement | undefined = $state();

  function handleWindowKeydown(e: KeyboardEvent) {
    const target = e.target as HTMLElement | null;
    const isInput =
      target?.tagName === "INPUT" ||
      target?.tagName === "TEXTAREA" ||
      target?.tagName === "SELECT" ||
      target?.isContentEditable;

    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      searchInput?.focus();
    } else if (e.key === "/" && !isInput) {
      e.preventDefault();
      searchInput?.focus();
    }
  }

  let filteredGames = $derived.by(() => {
    const query = searchQuery.trim().toLowerCase();
    const list = query
      ? games.filter((g) => g.title.toLowerCase().includes(query))
      : [...games];

    list.sort((a, b) => {
      if (sortBy === "alphabetical") {
        return a.title.localeCompare(b.title);
      }
      if (sortBy === "mostPlayed") {
        return b.totalPlaytimeSeconds - a.totalPlaytimeSeconds;
      }
      const aTime = a.lastPlayedAt ? Date.parse(a.lastPlayedAt) : 0;
      const bTime = b.lastPlayedAt ? Date.parse(b.lastPlayedAt) : 0;
      return bTime - aTime;
    });

    return list;
  });
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div class="flex h-full flex-col">
  <header class="flex flex-wrap items-center justify-between gap-4 border-b border-[#262b36] px-6 py-4">
    <div>
      <h1 class="text-xl font-semibold text-white">Library</h1>
      <p class="text-xs text-slate-400">
        {games.length} {games.length === 1 ? "game" : "games"} installed locally
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-3">
      <div class="relative">
        <Search class="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400" />
        <input
          bind:this={searchInput}
          type="text"
          bind:value={searchQuery}
          placeholder="Search games... ( / )"
          class="w-60 rounded-lg border border-[#262b36] bg-[#181b21] py-2 pr-3 pl-9 text-sm text-slate-100 placeholder-slate-500 outline-none transition focus:border-blue-500"
        />
      </div>

      <div class="relative flex items-center">
        <ArrowUpDown class="pointer-events-none absolute left-3 h-4 w-4 text-slate-400" />
        <select
          bind:value={sortBy}
          class="cursor-pointer appearance-none rounded-lg border border-[#262b36] bg-[#181b21] py-2 pr-8 pl-9 text-sm text-slate-200 outline-none transition focus:border-blue-500"
        >
          <option value="alphabetical">Alphabetical</option>
          <option value="recentlyPlayed">Recently Played</option>
          <option value="mostPlayed">Most Played</option>
        </select>
      </div>
    </div>
  </header>

  <div class="flex-1 overflow-y-auto p-6">
    {#if games.length === 0}
      <div
        class="flex h-full min-h-[360px] flex-col items-center justify-center rounded-2xl border border-dashed border-[#262b36] bg-[#14171d] p-8 text-center"
      >
        <div class="mb-4 flex h-14 w-14 items-center justify-center rounded-2xl bg-[#181b21] text-blue-400">
          <Gamepad2 class="h-7 w-7" />
        </div>
        <h2 class="text-lg font-semibold text-white">No local games yet</h2>
        <p class="mt-1 max-w-md text-sm text-slate-400">
          Add a Windows <code class="text-slate-300">.exe</code> or scan a game folder to create
          an isolated prefix and launch with <code class="text-slate-300">umu-run</code>.
        </p>
        <button
          type="button"
          onclick={onAddGame}
          class="mt-5 flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-4 py-2.5 text-sm font-medium text-white transition hover:bg-blue-500"
        >
          <Plus class="h-4 w-4" />
          Add Your First Game
        </button>
      </div>
    {:else if filteredGames.length === 0}
      <div class="flex h-64 flex-col items-center justify-center text-center text-slate-400">
        <p class="text-sm">No games match &ldquo;{searchQuery}&rdquo;.</p>
      </div>
    {:else}
      <div class="grid grid-cols-2 gap-5 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6">
        {#each filteredGames as game (game.id)}
          <GameCard
            {game}
            isRunning={runningGameIds.has(game.id)}
            onPlay={onPlayGame}
            onStop={onStopGame}
            onOpenDetails={onOpenDetails}
          />
        {/each}
      </div>
    {/if}
  </div>
</div>
