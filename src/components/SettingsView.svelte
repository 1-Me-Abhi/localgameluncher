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
  <div class="mx-auto max-w-3xl space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-xl font-semibold tracking-tight text-[var(--lp-text)]">Settings</h1>
        <p class="text-xs text-[var(--lp-text-muted)]">
          Global defaults, Proton runners, and system dependency checks
        </p>
      </div>
      <button
        type="button"
        onclick={handleRefresh}
        disabled={refreshing}
        class="flex cursor-pointer items-center gap-1.5 rounded-full border border-[var(--lp-border-strong)] bg-[var(--lp-surface)] px-4 py-2 text-xs font-medium text-[var(--lp-text)] transition hover:bg-[var(--lp-surface-hover)]"
      >
        <RefreshCw class="h-3.5 w-3.5 {refreshing ? 'animate-spin' : ''}" />
        Rescan System
      </button>
    </div>

    <!-- Dependency Health Check -->
    <section class="rounded-[20px] border border-[var(--lp-border)] bg-[var(--lp-surface)] p-5 shadow-[var(--lp-inner-highlight)]">
      <h2 class="text-sm font-semibold text-[var(--lp-text)]">Dependency Health Check</h2>
      <p class="mt-0.5 text-xs text-[var(--lp-text-muted)]">
        Tools checked in <code class="font-mono text-[var(--lp-text)]">$PATH</code>
        {#if systemInfo?.isArm64}
          (ARM64 / <code class="font-mono text-[var(--lp-text)]">aarch64</code> Linux host detected)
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
            <div class="flex items-start gap-3 rounded-2xl border border-[var(--lp-border)] bg-[var(--lp-surface-subtle)] p-3.5">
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
                  <span class="font-mono text-xs font-semibold text-[var(--lp-text)]">
                    {dep.name}
                  </span>
                  <span
                    class="rounded-full px-2 py-0.5 text-[10px] font-medium {dep.ok
                      ? 'bg-emerald-500/15 text-emerald-400'
                      : dep.required
                        ? 'bg-rose-500/15 text-rose-400'
                        : 'bg-amber-500/15 text-amber-400'}"
                  >
                    {dep.ok ? "Installed" : dep.required ? "Missing (Required)" : "Not Found"}
                  </span>
                </div>
                <p class="mt-0.5 text-[11px] text-[var(--lp-text-muted)]">{dep.note}</p>
              </div>
            </div>
          {/each}

          {#if systemInfo?.isArm64}
            <div class="flex items-start gap-3 rounded-2xl border border-[var(--lp-border)] bg-[var(--lp-surface-subtle)] p-3.5 sm:col-span-2">
              {#if dependencies.fex || dependencies.box64}
                <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
              {:else}
                <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
              {/if}
              <div>
                <div class="flex flex-wrap items-center gap-2">
                  <span class="text-xs font-semibold text-[var(--lp-text)]">
                    ARM64 x86 Translation (FEX / Box64)
                  </span>
                  <span
                    class="rounded-full px-2 py-0.5 text-[10px] {dependencies.fex
                      ? 'bg-emerald-500/15 text-emerald-400'
                      : 'bg-[var(--lp-surface-hover)] text-[var(--lp-text-muted)]'}"
                  >
                    FEX: {dependencies.fex ? "Found" : "No"}
                  </span>
                  <span
                    class="rounded-full px-2 py-0.5 text-[10px] {dependencies.box64
                      ? 'bg-emerald-500/15 text-emerald-400'
                      : 'bg-[var(--lp-surface-hover)] text-[var(--lp-text-muted)]'}"
                  >
                    Box64: {dependencies.box64 ? "Found" : "No"}
                  </span>
                </div>
                <p class="mt-0.5 text-[11px] text-[var(--lp-text-muted)]">
                  Running x86/x86_64 Windows executables on ARM64 Linux typically uses Proton WoW64, FEX-Emu, or Box64.
                </p>
              </div>
            </div>
          {/if}
        </div>
      {/if}
    </section>

    <!-- Global Defaults Form -->
    <form
      onsubmit={handleSave}
      class="space-y-4 rounded-[20px] border border-[var(--lp-border)] bg-[var(--lp-surface)] p-5 shadow-[var(--lp-inner-highlight)]"
    >
      <h2 class="text-sm font-semibold text-[var(--lp-text)]">Global Defaults</h2>

      <div>
        <label for="set-prefix-dir" class="mb-1.5 block text-xs font-medium text-[var(--lp-text-muted)]">
          Default Prefix Base Directory
        </label>
        <input
          id="set-prefix-dir"
          type="text"
          bind:value={defaultPrefixBaseDir}
          class="w-full rounded-xl border border-[var(--lp-border-strong)] bg-[var(--lp-input)] px-3.5 py-2.5 font-mono text-xs text-[var(--lp-text)] outline-none focus:border-[var(--lp-accent)]"
        />
      </div>

      <div>
        <label for="set-proton" class="mb-1.5 block text-xs font-medium text-[var(--lp-text-muted)]">
          Default Proton Version
        </label>
        <select
          id="set-proton"
          bind:value={defaultProtonPath}
          class="w-full rounded-xl border border-[var(--lp-border-strong)] bg-[var(--lp-input)] px-3.5 py-2.5 text-sm text-[var(--lp-text)] outline-none focus:border-[var(--lp-accent)]"
        >
          {#each protonVersions as pv (pv.path)}
            <option value={pv.path}>{pv.name}</option>
          {/each}
        </select>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <button
          type="button"
          role="switch"
          aria-checked={globalMangoHud}
          onclick={() => (globalMangoHud = !globalMangoHud)}
          class="flex cursor-pointer items-center justify-between rounded-xl border border-[var(--lp-border)] bg-[var(--lp-surface-subtle)] px-3.5 py-2.5 text-sm text-[var(--lp-text)] transition hover:bg-[var(--lp-surface-hover)]"
        >
          <span>Enable MangoHud by default</span>
          <span
            class="relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors {globalMangoHud
              ? 'bg-emerald-500'
              : 'bg-slate-500/35'}"
          >
            <span
              class="inline-block h-5 w-5 rounded-full bg-white shadow-sm transition-transform {globalMangoHud
                ? 'translate-x-5'
                : 'translate-x-0.5'}"
            ></span>
          </span>
        </button>

        <button
          type="button"
          role="switch"
          aria-checked={globalGameMode}
          onclick={() => (globalGameMode = !globalGameMode)}
          class="flex cursor-pointer items-center justify-between rounded-xl border border-[var(--lp-border)] bg-[var(--lp-surface-subtle)] px-3.5 py-2.5 text-sm text-[var(--lp-text)] transition hover:bg-[var(--lp-surface-hover)]"
        >
          <span>Enable GameMode by default</span>
          <span
            class="relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors {globalGameMode
              ? 'bg-emerald-500'
              : 'bg-slate-500/35'}"
          >
            <span
              class="inline-block h-5 w-5 rounded-full bg-white shadow-sm transition-transform {globalGameMode
                ? 'translate-x-5'
                : 'translate-x-0.5'}"
            ></span>
          </span>
        </button>
      </div>

      {#if errorMsg}
        <div class="rounded-2xl border border-rose-500/40 bg-rose-950/50 px-3.5 py-2.5 text-xs text-rose-200">
          {errorMsg}
        </div>
      {/if}
      {#if statusMsg}
        <div class="rounded-2xl border border-emerald-500/40 bg-emerald-950/40 px-3.5 py-2.5 text-xs text-emerald-200">
          {statusMsg}
        </div>
      {/if}

      <div class="flex justify-end pt-2">
        <button
          type="submit"
          disabled={saving}
          style="background-color: var(--lp-accent)"
          class="flex cursor-pointer items-center gap-2 rounded-full px-5 py-2 text-sm font-semibold text-white shadow-[var(--lp-btn-highlight)] transition hover:brightness-110 disabled:opacity-60"
        >
          <Save class="h-4 w-4" />
          Save Defaults
        </button>
      </div>
    </form>

    <!-- Detected Proton Versions -->
    <section class="rounded-[20px] border border-[var(--lp-border)] bg-[var(--lp-surface)] p-5 shadow-[var(--lp-inner-highlight)]">
      <h2 class="text-sm font-semibold text-[var(--lp-text)]">
        Detected Proton Compatibility Tools ({protonVersions.length})
      </h2>
      <ul class="mt-3 space-y-2">
        {#each protonVersions as pv (pv.path)}
          <li class="flex items-center justify-between rounded-2xl border border-[var(--lp-border)] bg-[var(--lp-surface-subtle)] px-4 py-2.5 text-sm">
            <span class="font-medium text-[var(--lp-text)]">{pv.name}</span>
            <span class="text-xs text-[var(--lp-text-muted)]">{pv.source}</span>
          </li>
        {/each}
      </ul>
    </section>
  </div>
</div>
