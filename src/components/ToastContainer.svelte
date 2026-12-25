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
        class="pointer-events-auto flex items-start gap-2.5 rounded-xl border px-3.5 py-2.5 text-xs shadow-xl backdrop-blur-md {toast.kind === 'error'
          ? 'border-rose-500/40 bg-rose-950/90 text-rose-100'
          : toast.kind === 'success'
            ? 'border-emerald-500/40 bg-emerald-950/90 text-emerald-100'
            : 'border-blue-500/40 bg-[#181b21]/95 text-slate-100'}"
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
          class="cursor-pointer rounded p-0.5 text-slate-400 transition hover:bg-white/10 hover:text-white"
        >
          <X class="h-3.5 w-3.5" />
        </button>
      </div>
    {/each}
  </div>
{/if}
