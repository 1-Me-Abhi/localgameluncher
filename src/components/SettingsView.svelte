<script lang="ts">
  import { CheckCircle2, AlertTriangle, RefreshCw, Save } from "@lucide/svelte";
  import { api } from "../api";
  import type {
    AppSettings,
    DependencyStatus,
    ProtonVersion,
    SystemInfo,
  } from "../types";

  interface Props {
    settings: AppSettings;
    protonVersions: ProtonVersion[];
    dependencies: DependencyStatus | null;
    systemInfo: SystemInfo | null;
    onSettingsSaved: (settings: AppSettings) => void;
    onRefreshEnvironment: () => Promise<void>;
  }

  let {
    settings,
    protonVersions,
    dependencies,
    systemInfo,
    onSettingsSaved,
    onRefreshEnvironment,
  }: Props = $props();

  let defaultPrefixBaseDir = $state("");
  let defaultProtonPath = $state("GE-Proton");
  let globalMangoHud = $state(false);
  let globalGameMode = $state(false);
  let saving = $state(false);
  let refreshing = $state(false);
  let statusMsg = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);

  $effect(() => {
    defaultPrefixBaseDir = settings.defaultPrefixBaseDir;
    defaultProtonPath = settings.defaultProtonPath;
    globalMangoHud = settings.globalMangoHud;
    globalGameMode = settings.globalGameMode;
  });

  async function handleSave(e: SubmitEvent) {
    e.preventDefault();
    saving = true;
    statusMsg = null;
    errorMsg = null;
    try {
      const updated = await api.updateSettings({
        defaultPrefixBaseDir: defaultPrefixBaseDir.trim(),
        defaultProtonPath,
        globalMangoHud,
        globalGameMode,
      });
      onSettingsSaved(updated);
      statusMsg = "Global settings saved.";
    } catch (err) {
      errorMsg = String(err);
    } finally {
      saving = false;
    }
  }

  async function handleRefresh() {
    refreshing = true;
    try {
      await onRefreshEnvironment();
    } finally {
      refreshing = false;
    }
  }
</script>

<div class="flex-1 overflow-y-auto p-6">
  <div class="mx-auto max-w-3xl space-y-8">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-xl font-semibold text-white">Settings</h1>
        <p class="text-xs text-slate-400">
          Global defaults, Proton runners, and system dependency checks
        </p>
      </div>
      <button
        type="button"
        onclick={handleRefresh}
        disabled={refreshing}
        class="flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#262b36] bg-[#181b21] px-3 py-2 text-xs font-medium text-slate-200 hover:bg-[#262b36]"
      >
        <RefreshCw class="h-3.5 w-3.5 {refreshing ? 'animate-spin' : ''}" />
        Rescan System
      </button>
    </div>

    <!-- Dependency Health Check -->
    <section class="rounded-2xl border border-[#262b36] bg-[#181b21] p-5">
      <h2 class="text-sm font-semibold text-white">Dependency Health Check</h2>
      <p class="mt-0.5 text-xs text-slate-400">
        Tools checked in <code class="text-slate-300">$PATH</code>
        {#if systemInfo?.isArm64}
          (ARM64 / <code class="text-slate-300">aarch64</code> Linux host detected)
        {/if}
      </p>

      {#if dependencies}
        <div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2">
          {#each [
            { name: "umu-run", ok: dependencies.umuRun, required: true, note: "Required to run games via Proton" },
            { name: "gamemoderun", ok: dependencies.gamemoderun, required: false, note: "Optional CPU/GPU performance mode" },
            { name: "mangohud", ok: dependencies.mangohud, required: false, note: "Optional FPS & telemetry overlay" },
            { name: "winetricks", ok: dependencies.winetricks, required: false, note: "Optional DLL/runtime helper" },
          ] as dep (dep.name)}
            <div class="flex items-start gap-3 rounded-xl border border-[#262b36] bg-[#12151b] p-3">
              {#if dep.ok}
                <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
              {:else}
                <AlertTriangle
                  class="mt-0.5 h-4 w-4 shrink-0 {dep.required
                    ? 'text-rose-400'
                    : 'text-amber-400'}"
                />
              {/if}
              <div>
                <div class="flex items-center gap-2">
                  <span class="font-mono text-xs font-semibold text-slate-100">
                    {dep.name}
                  </span>
                  <span
                    class="rounded px-1.5 py-0.5 text-[10px] font-medium {dep.ok
                      ? 'bg-emerald-500/15 text-emerald-300'
                      : dep.required
                        ? 'bg-rose-500/15 text-rose-300'
                        : 'bg-amber-500/15 text-amber-300'}"
                  >
                    {dep.ok ? "Installed" : dep.required ? "Missing (Required)" : "Not Found"}
                  </span>
                </div>
                <p class="mt-0.5 text-[11px] text-slate-400">{dep.note}</p>
              </div>
            </div>
          {/each}

          {#if systemInfo?.isArm64}
            <div class="flex items-start gap-3 rounded-xl border border-[#262b36] bg-[#12151b] p-3 sm:col-span-2">
              {#if dependencies.fex || dependencies.box64}
                <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
              {:else}
                <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
              {/if}
              <div>
                <div class="flex flex-wrap items-center gap-2">
                  <span class="text-xs font-semibold text-slate-100">
                    ARM64 x86 Translation (FEX / Box64)
                  </span>
                  <span class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">
                    FEX: {dependencies.fex ? "Found" : "No"}
                  </span>
                  <span class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">
                    Box64: {dependencies.box64 ? "Found" : "No"}
                  </span>
                </div>
                <p class="mt-0.5 text-[11px] text-slate-400">
                  Running x86/x86_64 Windows executables on ARM64 Linux typically uses Proton WoW64, FEX-Emu, or Box64.
                </p>
              </div>
            </div>
          {/if}
        </div>
      {/if}
    </section>

    <!-- Global Defaults Form -->
    <form onsubmit={handleSave} class="space-y-4 rounded-2xl border border-[#262b36] bg-[#181b21] p-5">
      <h2 class="text-sm font-semibold text-white">Global Defaults</h2>

      <div>
        <label for="set-prefix-dir" class="mb-1 block text-xs font-medium text-slate-300">
          Default Prefix Base Directory
        </label>
        <input
          id="set-prefix-dir"
          type="text"
          bind:value={defaultPrefixBaseDir}
          class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
        />
      </div>

      <div>
        <label for="set-proton" class="mb-1 block text-xs font-medium text-slate-300">
          Default Proton Version
        </label>
        <select
          id="set-proton"
          bind:value={defaultProtonPath}
          class="w-full rounded-lg border border-[#262b36] bg-[#0f1115] px-3 py-2 text-sm text-slate-100 outline-none focus:border-blue-500"
        >
          {#each protonVersions as pv (pv.path)}
            <option value={pv.path}>{pv.name}</option>
          {/each}
        </select>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <label class="flex cursor-pointer items-center justify-between rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2.5 text-sm">
          <span>Enable MangoHud by default</span>
          <input type="checkbox" bind:checked={globalMangoHud} class="accent-blue-500" />
        </label>
        <label class="flex cursor-pointer items-center justify-between rounded-lg border border-[#262b36] bg-[#12151b] px-3 py-2.5 text-sm">
          <span>Enable GameMode by default</span>
          <input type="checkbox" bind:checked={globalGameMode} class="accent-blue-500" />
        </label>
      </div>

      {#if errorMsg}
        <div class="rounded-lg border border-rose-500/40 bg-rose-950/50 px-3 py-2 text-xs text-rose-300">
          {errorMsg}
        </div>
      {/if}
      {#if statusMsg}
        <div class="rounded-lg border border-emerald-500/40 bg-emerald-950/40 px-3 py-2 text-xs text-emerald-300">
          {statusMsg}
        </div>
      {/if}

      <div class="flex justify-end pt-2">
        <button
          type="submit"
          disabled={saving}
          class="flex cursor-pointer items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-60"
        >
          <Save class="h-4 w-4" />
          Save Defaults
        </button>
      </div>
    </form>

    <!-- Detected Proton Versions -->
    <section class="rounded-2xl border border-[#262b36] bg-[#181b21] p-5">
      <h2 class="text-sm font-semibold text-white">
        Detected Proton Compatibility Tools ({protonVersions.length})
      </h2>
      <ul class="mt-3 space-y-2">
        {#each protonVersions as pv (pv.path)}
          <li class="flex items-center justify-between rounded-xl border border-[#262b36] bg-[#12151b] px-4 py-2.5 text-sm">
            <span class="font-medium text-slate-100">{pv.name}</span>
            <span class="text-xs text-slate-400">{pv.source}</span>
          </li>
        {/each}
      </ul>
    </section>
  </div>
</div>
