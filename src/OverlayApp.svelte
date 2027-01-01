<script lang="ts">
  import WaveformMeter from "$lib/components/WaveformMeter.svelte";
  import { api } from "$lib/api/client";
  import { formatDuration } from "$lib/utils";
  import type { DictationSnapshot } from "$lib/api/types";
  import { onMount } from "svelte";
  import Check from "@lucide/svelte/icons/check";
  import Loader2 from "@lucide/svelte/icons/loader-circle";
  import Mic from "@lucide/svelte/icons/mic";
  import Square from "@lucide/svelte/icons/square";
  import X from "@lucide/svelte/icons/x";
  import AlertCircle from "@lucide/svelte/icons/circle-alert";

  let snap = $state<DictationSnapshot>({
    state: "listening",
    detectedLanguage: "en",
    languageConfidence: null,
    partialText: "",
    committedText: "",
    processedText: "",
    rmsLevel: 0,
    durationMs: 0,
    targetAppName: null,
    errorMessage: null,
    realTimeFactor: null,
    latencyMs: null,
  });

  onMount(() => {
    void api.getDictationSnapshot().then((s) => (snap = s));
    let unlisten: (() => void) | undefined;
    void api.onDictationState((s) => (snap = s)).then((fn) => (unlisten = fn));
    return () => unlisten?.();
  });

  const active = $derived(
    ["listening", "speech_detected"].includes(snap.state)
  );
  const label = $derived(
    snap.state === "loading_model"
      ? "Load"
      : snap.state === "listening"
        ? "Mic"
        : snap.state === "speech_detected"
          ? "Live"
          : snap.state === "processing"
            ? "Wait"
            : snap.state === "ready_to_insert"
              ? "Ready"
              : snap.state === "completed"
                ? "Done"
                : snap.state === "error"
                  ? "Err"
                  : ""
  );
</script>

<div
  class="flex h-[52px] w-[240px] items-center justify-between gap-2 rounded-full border border-white/20 bg-black/95 px-3 text-white shadow-lg"
>
  <div class="flex items-center gap-2 min-w-0">
    <span
      class="relative flex h-6 w-6 shrink-0 items-center justify-center rounded-full {snap.state === 'error'
        ? 'border border-dashed border-white/70 bg-white/10 text-white'
        : active
          ? 'bg-white text-black'
          : 'bg-white/12 text-neutral-200'}"
      title={label}
    >
      {#if snap.state === "loading_model" || snap.state === "processing"}
        <Loader2 size={13} class="animate-spin" />
      {:else if snap.state === "completed" || snap.state === "ready_to_insert"}
        <Check size={13} />
      {:else if snap.state === "error"}
        <AlertCircle size={13} />
      {:else}
        <Mic size={13} />
      {/if}
    </span>

    <WaveformMeter rms={snap.rmsLevel} active={active} bars={6} compact={true} onDark={true} />
  </div>

  <div class="flex items-center gap-1.5 text-[11px]">
    {#if snap.detectedLanguage}
      <span class="rounded border border-white/15 bg-white/10 px-1.5 py-0.5 font-mono text-[10px] uppercase text-white">
        {snap.detectedLanguage}
      </span>
    {/if}
    <span class="font-mono text-[10px] text-neutral-300">{formatDuration(snap.durationMs)}</span>
  </div>

  <div class="flex items-center gap-1">
    {#if active}
      <button
        type="button"
        aria-label="Stop dictation"
        onclick={() => void api.stopDictation()}
        class="flex h-6 w-6 items-center justify-center rounded-full bg-white text-black hover:bg-neutral-200 transition-colors cursor-pointer"
      >
        <Square size={10} />
      </button>
      <button
        type="button"
        aria-label="Cancel dictation"
        onclick={() => void api.cancelDictation()}
        class="flex h-6 w-6 items-center justify-center rounded-full bg-white/12 text-neutral-300 hover:bg-white/25 hover:text-white transition-colors cursor-pointer"
      >
        <X size={11} />
      </button>
    {:else if snap.state === "ready_to_insert" || snap.state === "error"}
      <button
        type="button"
        aria-label="Dismiss"
        onclick={() => void api.dismissOverlay()}
        class="flex h-6 w-6 items-center justify-center rounded-full bg-white/12 text-neutral-300 hover:bg-white/25 hover:text-white transition-colors cursor-pointer"
      >
        <X size={11} />
      </button>
    {/if}
  </div>
</div>
