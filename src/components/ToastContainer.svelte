<script lang="ts">
  import { AlertCircle, CheckCircle2, Info, X } from "@lucide/svelte";

  export interface ToastItem {
    id: number;
    kind: "info" | "success" | "error";
    message: string;
  }

  interface Props {
    toasts: ToastItem[];
    onDismiss: (id: number) => void;
  }

  let { toasts, onDismiss }: Props = $props();
</script>

{#if toasts.length > 0}
  <div class="pointer-events-none fixed right-5 bottom-5 z-[60] flex max-w-sm flex-col gap-2">
    {#each toasts as toast (toast.id)}
      <div
        class="pointer-events-auto flex items-start gap-2.5 rounded-2xl border px-3.5 py-2.5 text-xs shadow-2xl backdrop-blur-2xl {toast.kind === 'error'
          ? 'border-rose-500/40 bg-rose-950/90 text-rose-100'
          : toast.kind === 'success'
            ? 'border-emerald-500/40 bg-emerald-950/90 text-emerald-100'
            : 'border-[var(--lp-border-strong)] bg-[var(--lp-modal)] text-[var(--lp-text)]'}"
      >
        {#if toast.kind === "error"}
          <AlertCircle class="mt-0.5 h-4 w-4 shrink-0 text-rose-400" />
        {:else if toast.kind === "success"}
          <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
        {:else}
          <Info class="mt-0.5 h-4 w-4 shrink-0 text-blue-400" />
        {/if}

        <span class="flex-1 leading-relaxed">{toast.message}</span>

        <button
          type="button"
          onclick={() => onDismiss(toast.id)}
          class="cursor-pointer rounded-full p-0.5 text-[var(--lp-text-muted)] transition hover:bg-[var(--lp-surface-hover)] hover:text-[var(--lp-text)]"
        >
          <X class="h-3.5 w-3.5" />
        </button>
      </div>
    {/each}
  </div>
{/if}
