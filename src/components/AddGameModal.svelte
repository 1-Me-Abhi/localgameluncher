<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { FileCode, FolderSearch, Image as ImageIcon, Loader2, X } from "@lucide/svelte";
  import { api, resolveCoverSrc } from "../api";
  import type { Game, ProtonVersion, ScannedExe } from "../types";

  interface Props {
    isOpen: boolean;
    defaultProtonPath: string;
    protonVersions: ProtonVersion[];
    onClose: () => void;
    onGameAdded: (game: Game) => void;
  }

  let {
    isOpen,
    defaultProtonPath,
    protonVersions,
    onClose,
    onGameAdded,
  }: Props = $props();

  let title = $state("");
  let exePath = $state("");
  let scannedExes = $state<ScannedExe[]>([]);
  let protonPath = $state("");
  let coverSource = $state("");
  let scanning = $state(false);
  let submitting = $state(false);
  let error = $state<string | null>(null);

  $effect(() => {
    if (isOpen && !protonPath) {
      protonPath = defaultProtonPath;
    }
  });

  let previewSrc = $derived(
    coverSource.trim() ? resolveCoverSrc(coverSource.trim()) : null
  );

  function deriveTitleFromPath(path: string): string {
    const parts = path.split(/[\\/]/).filter(Boolean);
    if (parts.length === 0) return "";
    const last = parts[parts.length - 1];
    if (last.toLowerCase().endsWith(".exe")) {
      return last.slice(0, -4).replace(/[_-]+/g, " ").trim();
    }
    return last.replace(/[_-]+/g, " ").trim();
  }

  async function handlePickExe() {
    error = null;
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Windows Executable", extensions: ["exe"] }],
    });
    if (typeof selected === "string") {
      scannedExes = [];
      exePath = selected;
      if (!title.trim()) {
        title = deriveTitleFromPath(selected);
      }
    }
  }

  async function handlePickFolder() {
    error = null;
    const selected = await open({
      multiple: false,
      directory: true,
    });
    if (typeof selected === "string") {
      scanning = true;
      try {
        const found = await api.scanExeFiles(selected);
        scannedExes = found;
        if (found.length > 0) {
          exePath = found[0].path;
        } else {
          exePath = "";
          error = "No game .exe files found in this folder (depth <= 3).";
        }
        if (!title.trim()) {
          title = deriveTitleFromPath(selected);
        }
      } catch (err) {
        error = String(err);
      } finally {
        scanning = false;
      }
    }
  }

  async function handlePickCoverFile() {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    if (typeof selected === "string") {
      coverSource = selected;
    }
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    if (!title.trim()) {
      error = "Please enter a game title.";
      return;
    }
    if (!exePath.trim()) {
      error = "Please select a .exe file or scan a game folder.";
      return;
    }

    submitting = true;
    error = null;
    try {
      let created = await api.addGame({
        title: title.trim(),
        exePath: exePath.trim(),
        protonPath: protonPath || defaultProtonPath,
      });

      if (coverSource.trim()) {
        const savedCover = await api.saveCoverImage(created.id, coverSource.trim());
        created = await api.updateGame({
          ...created,
          coverImagePath: savedCover,
        });
      }

      onGameAdded(created);
      title = "";
      exePath = "";
      scannedExes = [];
      coverSource = "";
      onClose();
    } catch (err) {
      error = String(err);
    } finally {
      submitting = false;
    }
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (isOpen && e.key === "Escape") {
      onClose();
    }
  }}
/>

{#if isOpen}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-sm">
    <div class="w-full max-w-xl rounded-2xl border border-[#262b36] bg-[#181b21] shadow-2xl">
      <div class="flex items-center justify-between border-b border-[#262b36] px-6 py-4">
        <h2 class="text-lg font-semibold text-white">Add Local Game</h2>
        <button
          type="button"
          onclick={onClose}
          class="cursor-pointer rounded-lg p-1.5 text-slate-400 transition hover:bg-[#262b36] hover:text-white"
        >
          <X class="h-5 w-5" />
        </button>
      </div>

      <form onsubmit={handleSubmit} class="space-y-4 p-6">
        <div class="grid grid-cols-2 gap-3">
          <button
            type="button"
            onclick={handlePickExe}
            class="flex cursor-pointer items-center justify-center gap-2 rounded-xl border border-[#262b36] bg-[#12151b] px-4 py-3 text-sm font-medium text-slate-200 transition hover:border-blue-500/60 hover:bg-[#1c212b]"
          >
            <FileCode class="h-4 w-4 text-blue-400" />
            Select .exe File
          </button>
          <button
            type="button"
            onclick={handlePickFolder}
            disabled={scanning}
            class="flex cursor-pointer items-center justify-center gap-2 rounded-xl border border-[#262b36] bg-[#12151b] px-4 py-3 text-sm font-medium text-slate-200 transition hover:border-blue-500/60 hover:bg-[#1c212b] disabled:opacity-60"
          >
            {#if scanning}
              <Loader2 class="h-4 w-4 animate-spin text-blue-400" />
            {:else}
              <FolderSearch class="h-4 w-4 text-emerald-400" />
            {/if}
            Scan Game Folder
          </button>
        </div>

        {#if scannedExes.length > 0}
          <div>
            <label for="detected-exe" class="mb-1.5 block text-xs font-medium text-slate-300">
              Detected Executables ({scannedExes.length})
            </label>
            <select
              id="detected-exe"
              bind:value={exePath}
              class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
            >
              {#each scannedExes as exe (exe.path)}
                <option value={exe.path}>{exe.relativePath}</option>
              {/each}
            </select>
          </div>
        {/if}

        <div>
          <label for="exe-path" class="mb-1.5 block text-xs font-medium text-slate-300">
            Executable Path
          </label>
          <input
            id="exe-path"
            type="text"
            bind:value={exePath}
            placeholder="/home/user/Games/MyGame/game.exe"
            class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none focus:border-blue-500"
          />
        </div>

        <div>
          <label for="game-title" class="mb-1.5 block text-xs font-medium text-slate-300">
            Game Title
          </label>
          <input
            id="game-title"
            type="text"
            bind:value={title}
            placeholder="Example Game"
            class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none focus:border-blue-500"
          />
        </div>

        <div>
          <label for="proton-version" class="mb-1.5 block text-xs font-medium text-slate-300">
            Proton Version
          </label>
          <select
            id="proton-version"
            bind:value={protonPath}
            class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
          >
            {#each protonVersions as pv (pv.path)}
              <option value={pv.path}>{pv.name}</option>
            {/each}
          </select>
        </div>

        <div>
          <label for="cover-source" class="mb-1.5 block text-xs font-medium text-slate-300">
            Cover Art (Optional — Local File or Image URL)
          </label>
          <div class="flex items-center gap-2">
            <input
              id="cover-source"
              type="text"
              bind:value={coverSource}
              placeholder="/path/to/cover.jpg or https://..."
              class="flex-1 rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 placeholder-slate-500 outline-none focus:border-blue-500"
            />
            <button
              type="button"
              onclick={handlePickCoverFile}
              class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2 text-sm text-slate-200 transition hover:bg-[#262b36]"
            >
              <ImageIcon class="h-4 w-4 text-slate-400" />
              Browse
            </button>
          </div>
          {#if previewSrc}
            <div class="mt-2 flex items-center gap-3">
              <img
                src={previewSrc}
                alt="Cover preview"
                class="h-16 w-11 rounded border border-[#262b36] object-cover"
              />
              <span class="text-xs text-slate-400">Cover preview</span>
            </div>
          {/if}
        </div>

        {#if error}
          <div class="rounded-lg border border-rose-500/40 bg-rose-950/50 px-3 py-2 text-xs text-rose-300">
            {error}
          </div>
        {/if}

        <div class="flex justify-end gap-3 border-t border-[#262b36] pt-4">
          <button
            type="button"
            onclick={onClose}
            class="cursor-pointer rounded-lg border border-[#262b36] px-4 py-2 text-sm font-medium text-slate-300 transition hover:bg-[#262b36]"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={submitting}
            class="flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-blue-500 disabled:opacity-60"
          >
            {#if submitting}
              <Loader2 class="h-4 w-4 animate-spin" />
            {/if}
            Add Game
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}
