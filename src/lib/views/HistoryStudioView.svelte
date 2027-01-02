<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import { formatDuration } from "$lib/utils";
  import type { TranscriptRecord } from "$lib/api/types";
  import Copy from "@lucide/svelte/icons/copy";
  import Download from "@lucide/svelte/icons/download";
  import Search from "@lucide/svelte/icons/search";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import Save from "@lucide/svelte/icons/save";

  let searchQuery = $state("");
  let selectedId = $state<string | null>(null);
  let draftText = $state("");
  let showRawCompare = $state(false);

  const selected = $derived(
    store.history.find((h) => h.id === selectedId) ?? store.history[0] ?? null
  );

  $effect(() => {
    if (selected) {
      draftText = selected.processedText;
    }
  });

  async function runSearch() {
    await store.refreshHistory(searchQuery);
  }

  async function saveEdit(item: TranscriptRecord) {
    await api.updateHistoryText(item.id, draftText);
    await store.refreshHistory(searchQuery);
    store.notify("Saved studio edit");
  }

  async function exportItem(item: TranscriptRecord, format: "txt" | "srt" | "vtt" | "json") {
    const out = await api.exportTranscriptFormat(draftText, item.words, format);
    await navigator.clipboard.writeText(out);
    store.notify(`Copied ${format.toUpperCase()} export to clipboard`);
  }
</script>

<section class="flex h-full flex-col gap-4">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-lg font-semibold tracking-tight">{store.t("historyTitle")}</h1>
      <p class="text-xs text-fg-muted">
        {store.settings.historyEnabled && !store.settings.privacyMode
          ? store.t("historySubtitleOn")
          : store.t("historySubtitleOff")}
      </p>
    </div>

    <div class="flex items-center gap-2">
      <div class="flex items-center gap-1.5 rounded-lg border border-border bg-surface px-2.5 py-1.5">
        <Search size={13} class="text-fg-muted" />
        <input
          type="text"
          bind:value={searchQuery}
          oninput={() => void runSearch()}
          placeholder={store.t("searchTranscriptsPlaceholder")}
          class="w-44 bg-transparent text-xs outline-none"
        />
      </div>
    </div>
  </header>

  <div class="grid min-h-0 flex-1 grid-cols-1 gap-4 lg:grid-cols-12">
    <!-- Left transcript list -->
    <div class="lg:col-span-4 rounded-xl border border-border bg-surface overflow-y-auto divide-y divide-border">
      {#if store.history.length === 0}
        <p class="p-4 text-xs text-fg-muted">{store.t("noStoredTranscripts")}</p>
      {:else}
        {#each store.history as item}
          <button
            type="button"
            onclick={() => (selectedId = item.id)}
            class="w-full p-3 text-left transition-colors cursor-pointer {selected?.id === item.id
              ? 'bg-accent/10'
              : 'hover:bg-surface-2'}"
          >
            <div class="flex items-center justify-between text-[11px] text-fg-muted">
              <span>{item.language} · {item.source}</span>
              <span>{formatDuration(item.durationMs)}</span>
            </div>
            <p class="mt-1 line-clamp-2 text-xs text-fg">{item.processedText}</p>
          </button>
        {/each}
      {/if}
    </div>

    <!-- Right studio editor -->
    <div class="lg:col-span-8 flex flex-col gap-3 rounded-xl border border-border bg-surface p-4">
      {#if selected}
        <div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
          <div class="flex items-center gap-2">
            <Badge tone="accent">{selected.language}</Badge>
            <span class="text-xs text-fg-muted">
              {formatDuration(selected.durationMs)} · {selected.realTimeFactor.toFixed(2)}× RT
            </span>
          </div>
          <div class="flex flex-wrap items-center gap-1.5">
            <Button size="sm" onclick={() => (showRawCompare = !showRawCompare)}>
              {showRawCompare ? "Hide Raw Compare" : "Compare Raw"}
            </Button>
            <Button size="sm" onclick={() => void navigator.clipboard.writeText(draftText).then(() => store.notify(store.t("copiedBtn")))}>
              <Copy size={13} />
              {store.t("copyBtn")}
            </Button>
            <Button size="sm" variant="primary" onclick={() => void saveEdit(selected)}>
              <Save size={13} />
              Save
            </Button>
            <Button
              size="sm"
              variant="danger"
              aria-label={store.t("deleteAria")}
              title={store.t("deleteAria")}
              onclick={async () => {
                await api.deleteHistoryItem(selected.id);
                await store.refreshHistory(searchQuery);
              }}
            >
              <Trash2 size={13} />
            </Button>
          </div>
        </div>

        <div class="grid flex-1 gap-3 {showRawCompare ? 'grid-cols-2' : 'grid-cols-1'}">
          {#if showRawCompare}
            <div class="flex flex-col gap-1">
              <span class="text-[11px] font-medium text-fg-muted">Original TinyASR Output</span>
              <textarea
                readonly
                value={selected.rawText}
                class="min-h-48 flex-1 rounded-lg border border-border bg-bg p-3 text-xs text-fg-muted"
              ></textarea>
            </div>
          {/if}
          <div class="flex flex-col gap-1">
            <span class="text-[11px] font-medium text-fg-muted">Processed Studio Transcript</span>
            <textarea
              bind:value={draftText}
              style="font-size: var(--tv-transcript-size, 15px);"
              class="min-h-48 flex-1 rounded-lg border border-border bg-bg p-3 leading-relaxed outline-none focus:border-accent"
            ></textarea>
          </div>
        </div>

        {#if selected.words.length > 0}
          <div class="space-y-1.5">
            <span class="text-[11px] font-medium text-fg-muted">Word Timestamps ({selected.words.length} tokens)</span>
            <div class="flex max-h-28 flex-wrap gap-1 overflow-y-auto rounded-lg border border-border bg-bg p-2">
              {#each selected.words.slice(0, 120) as w}
                <span
                  title={`${w.start.toFixed(2)}s – ${w.end.toFixed(2)}s`}
                  class="rounded border border-border bg-surface px-1.5 py-0.5 text-[11px]"
                >
                  {w.text}
                  <span class="ml-1 font-mono text-[9px] text-fg-muted">{w.start.toFixed(1)}s</span>
                </span>
              {/each}
            </div>
          </div>
        {/if}

        <div class="flex flex-wrap items-center gap-2 pt-1">
          <span class="text-[11px] text-fg-muted flex items-center gap-1"><Download size={12} /> Export:</span>
          {#each ["txt", "srt", "vtt", "json"] as const as fmt}
            <Button size="sm" onclick={() => void exportItem(selected, fmt)}>Copy {fmt.toUpperCase()}</Button>
            <Button
              size="sm"
              variant="ghost"
              onclick={async () => {
                const content = await api.exportTranscriptFormat(draftText, selected.words, fmt);
                const saved = await api.saveExportedTranscript(`transcript-${selected.id.slice(0, 8)}`, fmt, content);
                if (saved) store.notify(`Saved .${fmt} export`);
              }}
            >
              Save .{fmt}
            </Button>
          {/each}
        </div>
      {:else}
        <div class="flex flex-1 items-center justify-center text-xs text-fg-muted">
          Select a transcript on the left to inspect timestamps, compare raw vs processed text, or export.
        </div>
      {/if}
    </div>
  </div>
</section>
