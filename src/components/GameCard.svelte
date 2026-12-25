<script lang="ts">
  import { Play, Settings, Square } from "@lucide/svelte";
  import { resolveCoverSrc } from "../api";
  import type { Game } from "../types";

  interface Props {
    game: Game;
    isRunning: boolean;
    onPlay: (game: Game) => void;
    onStop: (game: Game) => void;
    onOpenDetails: (game: Game) => void;
  }

  let { game, isRunning, onPlay, onStop, onOpenDetails }: Props = $props();

  let imgError = $state(false);
  let coverSrc = $derived(!imgError ? resolveCoverSrc(game.coverImagePath) : null);

  function getMonogram(title: string): string {
    const words = title.trim().split(/\s+/).filter(Boolean);
    if (words.length === 0) return "?";
    if (words.length === 1) return words[0].slice(0, 2).toUpperCase();
    return (words[0][0] + words[1][0]).toUpperCase();
  }
</script>

<div
  class="group relative flex flex-col overflow-hidden rounded-[20px] border bg-[var(--lp-surface)] shadow-[var(--lp-inner-highlight)] transition-all duration-200 hover:-translate-y-0.5 hover:shadow-xl hover:shadow-black/30 {isRunning
    ? 'border-emerald-500/50'
    : 'border-[var(--lp-border)] hover:border-[var(--lp-accent)]'}"
>
  <div class="relative aspect-[2/3] w-full overflow-hidden bg-[#12151b]">
    {#if coverSrc}
      <img
        src={coverSrc}
        alt={game.title}
        onerror={() => (imgError = true)}
        class="h-full w-full object-cover transition-transform duration-300 group-hover:scale-105"
      />
    {:else}
      <div
        class="flex h-full w-full flex-col items-center justify-center bg-gradient-to-br from-[#1b2230] via-[#151922] to-[#0f1115] p-4 text-center"
      >
        <div
          class="mb-3 flex h-16 w-16 items-center justify-center rounded-2xl border border-white/10 bg-white/[0.06] text-xl font-bold tracking-wider text-blue-400"
        >
          {getMonogram(game.title)}
        </div>
        <span class="line-clamp-3 text-sm font-semibold text-slate-200">
          {game.title}
        </span>
      </div>
    {/if}

    {#if isRunning}
      <div
        class="absolute top-2.5 left-2.5 flex items-center gap-1.5 rounded-full border border-emerald-500/40 bg-emerald-950/85 px-2.5 py-1 text-[11px] font-medium text-emerald-300 backdrop-blur-sm"
      >
        <span class="h-2 w-2 animate-pulse rounded-full bg-emerald-400"></span>
        Running
      </div>
    {/if}

    <div
      class="absolute inset-0 flex flex-col justify-end bg-gradient-to-t from-black/90 via-black/40 to-transparent p-3 opacity-0 transition-opacity duration-200 group-hover:opacity-100"
    >
      <div class="flex items-center gap-2">
        {#if isRunning}
          <button
            type="button"
            onclick={() => onStop(game)}
            class="flex flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-full bg-rose-600 px-3 py-2 text-xs font-semibold text-white shadow-[var(--lp-btn-highlight)] transition hover:bg-rose-500"
          >
            <Square class="h-3.5 w-3.5 fill-current" />
            Stop
          </button>
        {:else}
          <button
            type="button"
            onclick={() => onPlay(game)}
            style="background-color: var(--lp-accent)"
            class="flex flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-full px-3 py-2 text-xs font-semibold text-white shadow-[var(--lp-btn-highlight)] transition hover:brightness-110"
          >
            <Play class="h-3.5 w-3.5 fill-current" />
            Play
          </button>
        {/if}

        <button
          type="button"
          onclick={() => onOpenDetails(game)}
          title="Settings / Details"
          class="flex cursor-pointer items-center justify-center rounded-full border border-white/15 bg-[#181b21]/85 p-2 text-slate-200 backdrop-blur-md transition hover:bg-white/[0.14] hover:text-white"
        >
          <Settings class="h-4 w-4" />
        </button>
      </div>
    </div>
  </div>

  <div class="flex items-center justify-between gap-2 border-t border-[var(--lp-border)] px-3.5 py-2.5">
    <p class="truncate text-sm font-medium text-[var(--lp-text)]" title={game.title}>
      {game.title}
    </p>
  </div>
</div>
