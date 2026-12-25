<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import {
    Clock,
    FolderOpen,
    Image as ImageIcon,
    Play,
    Plus,
    Save,
    Square,
    Trash2,
    Wrench,
    X,
  } from "@lucide/svelte";
  import { api, resolveCoverSrc } from "../api";
  import type { Game, ProtonVersion } from "../types";

  interface Props {
    game: Game | null;
    isRunning: boolean;
    protonVersions: ProtonVersion[];
    onClose: () => void;
    onPlay: (game: Game) => void;
    onStop: (game: Game) => void;
    onGameUpdated: (game: Game) => void;
    onGameRemoved: (gameId: string) => void;
  }

  let {
    game,
    isRunning,
    protonVersions,
    onClose,
    onPlay,
    onStop,
    onGameUpdated,
    onGameRemoved,
  }: Props = $props();

  type Tab = "general" | "proton" | "advanced";
  let activeTab = $state<Tab>("general");

  let title = $state("");
  let exePath = $state("");
  let workingDir = $state("");
  let coverSource = $state("");
  let protonPath = $state("GE-Proton");
  let umuGameId = $state("umu-default");
  let prefixPath = $state("");
  let enableMangoHud = $state(false);
  let enableGameMode = $state(false);
  let enableEsync = $state(true);
  let enableFsync = $state(true);
  let launchArgsText = $state("");
  let envRows = $state<{ key: string; value: string }[]>([]);

  let saving = $state(false);
  let confirmDeletePrefix = $state(false);
  let confirmRemoveGame = $state(false);
  let statusMsg = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);

  $effect(() => {
    if (game) {
      activeTab = "general";
      title = game.title;
      exePath = game.exePath;
      workingDir = game.workingDir;
      coverSource = game.coverImagePath ?? "";
      protonPath = game.protonPath;
      umuGameId = game.umuGameId;
      prefixPath = game.prefixPath;
      enableMangoHud = game.enableMangoHud;
      enableGameMode = game.enableGameMode;
      enableEsync = game.enableEsync;
      enableFsync = game.enableFsync;
      launchArgsText = game.launchArgs.join(" ");
      envRows = Object.entries(game.envVars).map(([key, value]) => ({
        key,
        value,
      }));
      confirmDeletePrefix = false;
      confirmRemoveGame = false;
      statusMsg = null;
      errorMsg = null;
    }
  });

  let previewSrc = $derived(
    coverSource.trim() ? resolveCoverSrc(coverSource.trim()) : null
  );

  function formatPlaytime(seconds: number): string {
    if (seconds < 60) return `${seconds}s`;
    const mins = Math.floor(seconds / 60);
    const hrs = Math.floor(mins / 60);
    const remMins = mins % 60;
    return hrs > 0 ? `${hrs}h ${remMins}m` : `${mins}m`;
  }

  function formatLastPlayed(iso: string | null): string {
    if (!iso) return "Never";
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? "Never" : d.toLocaleString();
  }

  async function handlePickCover() {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    if (typeof selected === "string") {
      coverSource = selected;
    }
  }

  function addEnvRow() {
    envRows = [...envRows, { key: "", value: "" }];
  }

  function removeEnvRow(idx: number) {
    envRows = envRows.filter((_, i) => i !== idx);
  }

  async function handleSave() {
    if (!game) return;
    saving = true;
    errorMsg = null;
    statusMsg = null;
    try {
      let finalCover = game.coverImagePath;
      const trimmedCover = coverSource.trim();
      if (!trimmedCover) {
        finalCover = null;
      } else if (trimmedCover !== (game.coverImagePath ?? "")) {
        finalCover = await api.saveCoverImage(game.id, trimmedCover);
        coverSource = finalCover;
      }

      const envVars: Record<string, string> = {};
      for (const row of envRows) {
        const k = row.key.trim();
        if (k) envVars[k] = row.value;
      }

      const launchArgs = launchArgsText
        .trim()
        .split(/\s+/)
        .filter(Boolean);

      const updated = await api.updateGame({
        ...game,
        title: title.trim() || game.title,
        exePath: exePath.trim(),
        workingDir: workingDir.trim(),
        coverImagePath: finalCover,
        prefixPath: prefixPath.trim(),
        protonPath,
        umuGameId: umuGameId.trim() || "umu-default",
        launchArgs,
        envVars,
        enableMangoHud,
        enableGameMode,
        enableEsync,
        enableFsync,
      });

      onGameUpdated(updated);
      statusMsg = "Settings saved.";
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
  }

  async function handleOpenPrefix() {
    errorMsg = null;
    try {
      await api.openFolder(prefixPath);
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleOpenGameDir() {
    errorMsg = null;
    try {
      await api.openFolder(workingDir);
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleWinetricks() {
    if (!game) return;
    errorMsg = null;
    statusMsg = null;
    try {
      await api.runWinetricks(game.id);
      statusMsg = "Launched winetricks via umu-run.";
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleDeletePrefix() {
    if (!game) return;
    errorMsg = null;
    statusMsg = null;
    try {
      await api.deletePrefix(game.id);
      confirmDeletePrefix = false;
      statusMsg = "Prefix deleted (game files untouched).";
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleRemoveGame() {
    if (!game) return;
    try {
      await api.removeGame(game.id);
      onGameRemoved(game.id);
      onClose();
    } catch (err) {
      errorMsg = String(err);
    }
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (game && e.key === "Escape") {
      onClose();
    }
  }}
/>

{#if game}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-4 backdrop-blur-sm">
    <div class="flex max-h-[90vh] w-full max-w-4xl flex-col overflow-hidden rounded-2xl border border-[#262b36] bg-[#181b21] shadow-2xl">
      <div class="flex items-center justify-between border-b border-[#262b36] px-6 py-4">
        <h2 class="truncate text-lg font-semibold text-white">{game.title}</h2>
        <button
          type="button"
          onclick={onClose}
          class="cursor-pointer rounded-lg p-1.5 text-slate-400 transition hover:bg-[#262b36] hover:text-white"
        >
          <X class="h-5 w-5" />
        </button>
      </div>

      <div class="grid flex-1 grid-cols-1 overflow-y-auto md:grid-cols-[240px_1fr]">
        <!-- Left summary column -->
        <div class="flex flex-col gap-4 border-b border-[#262b36] bg-[#13161c] p-5 md:border-r md:border-b-0">
          <div class="aspect-[2/3] w-full overflow-hidden rounded-xl border border-[#262b36] bg-[#0f1115]">
            {#if previewSrc}
              <img src={previewSrc} alt={game.title} class="h-full w-full object-cover" />
            {:else}
              <div class="flex h-full items-center justify-center p-4 text-center text-sm font-semibold text-slate-400">
                {game.title}
              </div>
            {/if}
          </div>

          {#if isRunning}
            <button
              type="button"
              onclick={() => onStop(game)}
              class="flex w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-rose-600 px-4 py-3 text-sm font-semibold text-white transition hover:bg-rose-500"
            >
              <Square class="h-4 w-4 fill-current" />
              Stop Game
            </button>
          {:else}
            <button
              type="button"
              onclick={() => onPlay(game)}
              class="flex w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-blue-600 px-4 py-3 text-sm font-semibold text-white transition hover:bg-blue-500"
            >
              <Play class="h-4 w-4 fill-current" />
              Play Game
            </button>
          {/if}

          <div class="space-y-2 rounded-xl border border-[#262b36] bg-[#181b21] p-3 text-xs">
            <div class="flex items-center justify-between text-slate-400">
              <span class="flex items-center gap-1.5">
                <Clock class="h-3.5 w-3.5" />
                Playtime
              </span>
              <span class="font-medium text-slate-200">
                {formatPlaytime(game.totalPlaytimeSeconds)}
              </span>
            </div>
            <div class="flex flex-col gap-0.5 text-slate-400">
              <span>Last Played</span>
              <span class="font-medium text-slate-200">
                {formatLastPlayed(game.lastPlayedAt)}
              </span>
            </div>
          </div>
        </div>

        <!-- Right tabs column -->
        <div class="flex flex-col p-6">
          <div class="mb-5 flex gap-2 border-b border-[#262b36] pb-3">
            <button
              type="button"
              onclick={() => (activeTab = "general")}
              class="cursor-pointer rounded-lg px-3 py-1.5 text-sm font-medium transition {activeTab === 'general'
                ? 'bg-blue-600 text-white'
                : 'text-slate-400 hover:bg-[#262b36] hover:text-slate-200'}"
            >
              General
            </button>
            <button
              type="button"
              onclick={() => (activeTab = "proton")}
              class="cursor-pointer rounded-lg px-3 py-1.5 text-sm font-medium transition {activeTab === 'proton'
                ? 'bg-blue-600 text-white'
                : 'text-slate-400 hover:bg-[#262b36] hover:text-slate-200'}"
            >
              Proton / Wine
            </button>
            <button
              type="button"
              onclick={() => (activeTab = "advanced")}
              class="cursor-pointer rounded-lg px-3 py-1.5 text-sm font-medium transition {activeTab === 'advanced'
                ? 'bg-blue-600 text-white'
                : 'text-slate-400 hover:bg-[#262b36] hover:text-slate-200'}"
            >
              Advanced
            </button>
          </div>

          <div class="flex-1 space-y-4">
            {#if activeTab === "general"}
              <div>
                <label for="gd-title" class="mb-1 block text-xs font-medium text-slate-300">
                  Title
                </label>
                <input
                  id="gd-title"
                  type="text"
                  bind:value={title}
                  class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
                />
              </div>

              <div>
                <label for="gd-exe" class="mb-1 block text-xs font-medium text-slate-300">
                  Executable Path
                </label>
                <input
                  id="gd-exe"
                  type="text"
                  bind:value={exePath}
                  class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
                />
              </div>

              <div>
                <label for="gd-workdir" class="mb-1 block text-xs font-medium text-slate-300">
                  Working Directory
                </label>
                <input
                  id="gd-workdir"
                  type="text"
                  bind:value={workingDir}
                  class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
                />
              </div>

              <div>
                <label for="gd-cover" class="mb-1 block text-xs font-medium text-slate-300">
                  Cover Art (Local Path or URL)
                </label>
                <div class="flex gap-2">
                  <input
                    id="gd-cover"
                    type="text"
                    bind:value={coverSource}
                    class="flex-1 rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
                  />
                  <button
                    type="button"
                    onclick={handlePickCover}
                    class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2 text-sm text-slate-200 hover:bg-[#262b36]"
                  >
                    <ImageIcon class="h-4 w-4 text-slate-400" />
                    Browse
                  </button>
                </div>
              </div>

              <div class="border-t border-[#262b36] pt-4">
                {#if confirmRemoveGame}
                  <div class="flex items-center justify-between rounded-lg border border-rose-500/40 bg-rose-950/40 px-3 py-2 text-xs text-rose-200">
                    <span>Remove "{game.title}" from library? (Game files are kept)</span>
                    <div class="flex gap-2">
                      <button
                        type="button"
                        onclick={() => (confirmRemoveGame = false)}
                        class="cursor-pointer rounded px-2 py-1 text-slate-300 hover:bg-[#262b36]"
                      >
                        Cancel
                      </button>
                      <button
                        type="button"
                        onclick={handleRemoveGame}
                        class="cursor-pointer rounded bg-rose-600 px-2.5 py-1 font-medium text-white hover:bg-rose-500"
                      >
                        Confirm
                      </button>
                    </div>
                  </div>
                {:else}
                  <button
                    type="button"
                    onclick={() => (confirmRemoveGame = true)}
                    class="flex cursor-pointer items-center gap-1.5 text-xs font-medium text-rose-400 hover:text-rose-300"
                  >
                    <Trash2 class="h-3.5 w-3.5" />
                    Remove from Library
                  </button>
                {/if}
              </div>
            {:else if activeTab === "proton"}
              <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <div>
                  <label for="gd-proton" class="mb-1 block text-xs font-medium text-slate-300">
                    Proton Version
                  </label>
                  <select
                    id="gd-proton"
                    bind:value={protonPath}
                    class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
                  >
                    {#each protonVersions as pv (pv.path)}
                      <option value={pv.path}>{pv.name}</option>
                    {/each}
                  </select>
                </div>

                <div>
                  <label for="gd-umuid" class="mb-1 block text-xs font-medium text-slate-300">
                    UMU Game ID
                  </label>
                  <input
                    id="gd-umuid"
                    type="text"
                    bind:value={umuGameId}
                    placeholder="umu-default"
                    class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
                  />
                </div>
              </div>

              <div>
                <label for="gd-prefix" class="mb-1 block text-xs font-medium text-slate-300">
                  Wine Prefix Path
                </label>
                <input
                  id="gd-prefix"
                  type="text"
                  bind:value={prefixPath}
                  class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
                />
              </div>

              <div class="grid grid-cols-2 gap-3 pt-1">
                <label class="flex cursor-pointer items-center justify-between rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2.5 text-sm">
                  <span>MangoHud</span>
                  <input type="checkbox" bind:checked={enableMangoHud} class="accent-blue-500" />
                </label>
                <label class="flex cursor-pointer items-center justify-between rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2.5 text-sm">
                  <span>GameMode</span>
                  <input type="checkbox" bind:checked={enableGameMode} class="accent-blue-500" />
                </label>
                <label class="flex cursor-pointer items-center justify-between rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2.5 text-sm">
                  <span>Esync</span>
                  <input type="checkbox" bind:checked={enableEsync} class="accent-blue-500" />
                </label>
                <label class="flex cursor-pointer items-center justify-between rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2.5 text-sm">
                  <span>Fsync</span>
                  <input type="checkbox" bind:checked={enableFsync} class="accent-blue-500" />
                </label>
              </div>

              <div class="space-y-2 border-t border-[#262b36] pt-4">
                <p class="text-xs font-medium text-slate-400">Prefix &amp; Folder Actions</p>
                <div class="flex flex-wrap gap-2">
                  <button
                    type="button"
                    onclick={handleOpenPrefix}
                    class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2 text-xs font-medium text-slate-200 hover:bg-[#262b36]"
                  >
                    <FolderOpen class="h-3.5 w-3.5 text-blue-400" />
                    Open Prefix Folder
                  </button>
                  <button
                    type="button"
                    onclick={handleOpenGameDir}
                    class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2 text-xs font-medium text-slate-200 hover:bg-[#262b36]"
                  >
                    <FolderOpen class="h-3.5 w-3.5 text-emerald-400" />
                    Open Game Folder
                  </button>
                  <button
                    type="button"
                    onclick={handleWinetricks}
                    class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2 text-xs font-medium text-slate-200 hover:bg-[#262b36]"
                  >
                    <Wrench class="h-3.5 w-3.5 text-amber-400" />
                    Run winetricks
                  </button>
                  {#if !confirmDeletePrefix}
                    <button
                      type="button"
                      onclick={() => (confirmDeletePrefix = true)}
                      class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-rose-500/30 bg-rose-950/30 px-3 py-2 text-xs font-medium text-rose-300 hover:bg-rose-950/60"
                    >
                      <Trash2 class="h-3.5 w-3.5" />
                      Delete Prefix
                    </button>
                  {/if}
                </div>

                {#if confirmDeletePrefix}
                  <div class="flex items-center justify-between rounded-lg border border-rose-500/40 bg-rose-950/40 px-3 py-2 text-xs text-rose-200">
                    <span>Delete prefix folder? Game files will NOT be deleted.</span>
                    <div class="flex gap-2">
                      <button
                        type="button"
                        onclick={() => (confirmDeletePrefix = false)}
                        class="cursor-pointer rounded px-2 py-1 text-slate-300 hover:bg-[#262b36]"
                      >
                        Cancel
                      </button>
                      <button
                        type="button"
                        onclick={handleDeletePrefix}
                        class="cursor-pointer rounded bg-rose-600 px-2.5 py-1 font-medium text-white hover:bg-rose-500"
                      >
                        Delete
                      </button>
                    </div>
                  </div>
                {/if}
              </div>
            {:else if activeTab === "advanced"}
              <div>
                <label for="gd-args" class="mb-1 block text-xs font-medium text-slate-300">
                  Launch Arguments (space-separated)
                </label>
                <input
                  id="gd-args"
                  type="text"
                  bind:value={launchArgsText}
                  placeholder="-fullscreen -skipintro"
                  class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 font-mono text-sm text-slate-100 outline-none focus:border-blue-500"
                />
              </div>

              <div>
                <div class="mb-2 flex items-center justify-between">
                  <span class="text-xs font-medium text-slate-300">
                    Custom Environment Variables
                  </span>
                  <button
                    type="button"
                    onclick={addEnvRow}
                    class="flex cursor-pointer items-center gap-1 rounded-md border border-[#262b36] bg-[#12151b] px-2.5 py-1 text-xs text-slate-200 hover:bg-[#262b36]"
                  >
                    <Plus class="h-3.5 w-3.5" />
                    Add Variable
                  </button>
                </div>

                {#if envRows.length === 0}
                  <p class="rounded-lg border border-dashed border-[#262b36] p-3 text-center text-xs text-slate-500">
                    No custom environment variables configured.
                  </p>
                {:else}
                  <div class="space-y-2">
                    {#each envRows as row, idx (idx)}
                      <div class="flex items-center gap-2">
                        <input
                          type="text"
                          bind:value={row.key}
                          placeholder="KEY"
                          class="w-40 rounded-lg border border-[#262b36] bg-[#0f1115] px-2.5 py-1.5 font-mono text-xs text-slate-100 outline-none focus:border-blue-500"
                        />
                        <span class="text-slate-500">=</span>
                        <input
                          type="text"
                          bind:value={row.value}
                          placeholder="value"
                          class="flex-1 rounded-lg border border-[#262b36] bg-[#0f1115] px-2.5 py-1.5 font-mono text-xs text-slate-100 outline-none focus:border-blue-500"
                        />
                        <button
                          type="button"
                          onclick={() => removeEnvRow(idx)}
                          class="cursor-pointer rounded p-1.5 text-slate-400 hover:bg-[#262b36] hover:text-rose-400"
                        >
                          <Trash2 class="h-3.5 w-3.5" />
                        </button>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            {/if}
          </div>

          {#if errorMsg}
            <div class="mt-4 rounded-lg border border-rose-500/40 bg-rose-950/50 px-3 py-2 text-xs text-rose-300">
              {errorMsg}
            </div>
          {/if}
          {#if statusMsg}
            <div class="mt-4 rounded-lg border border-emerald-500/40 bg-emerald-950/40 px-3 py-2 text-xs text-emerald-300">
              {statusMsg}
            </div>
          {/if}

          <div class="mt-5 flex justify-end gap-3 border-t border-[#262b36] pt-4">
            <button
              type="button"
              onclick={onClose}
              class="cursor-pointer rounded-lg border border-[#262b36] px-4 py-2 text-sm font-medium text-slate-300 hover:bg-[#262b36]"
            >
              Close
            </button>
            <button
              type="button"
              onclick={handleSave}
              disabled={saving}
              class="flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-60"
            >
              <Save class="h-4 w-4" />
              Save Changes
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}
