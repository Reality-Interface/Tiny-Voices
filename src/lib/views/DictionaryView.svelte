<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import type { DictionaryEntry } from "$lib/api/types";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import Download from "@lucide/svelte/icons/download";
  import Upload from "@lucide/svelte/icons/upload";
  import Search from "@lucide/svelte/icons/search";

  let query = $state("");
  let phrase = $state("");
  let replacement = $state("");
  let languageCode = $state("");
  let caseSensitive = $state(false);
  let enableBias = $state(true);
  let enableReplace = $state(true);

  const filtered = $derived(
    store.dictionary.filter((d) => {
      const q = query.trim().toLowerCase();
      return !q || d.phrase.toLowerCase().includes(q) || d.replacement.toLowerCase().includes(q);
    })
  );

  async function addEntry() {
    if (!phrase.trim()) return;
    const entry: DictionaryEntry = {
      id: 0,
      phrase: phrase.trim(),
      replacement: replacement.trim() || phrase.trim(),
      languageCode: languageCode.trim() || null,
      caseSensitive,
      enableContextBiasing: enableBias,
      enablePostReplace: enableReplace,
      notes: "",
    };
    await api.upsertDictionaryEntry(entry);
    store.dictionary = await api.listDictionary();
    phrase = "";
    replacement = "";
  }

  async function exportDict(fmt: "json" | "csv") {
    const data = await api.exportDictionary(fmt);
    await navigator.clipboard.writeText(data);
    store.notify(`Exported dictionary (${fmt.toUpperCase()}) to clipboard`);
  }

  async function importFromClipboard(fmt: "json" | "csv") {
    const raw = await navigator.clipboard.readText();
    const count = await api.importDictionary(raw, fmt);
    store.dictionary = await api.listDictionary();
    store.notify(`Imported ${count} entries`);
  }
</script>

<section class="space-y-4">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-lg font-semibold tracking-tight">{store.t("dictTitle")}</h1>
      <p class="text-xs text-fg-muted">{store.t("dictSubtitle")}</p>
    </div>
    <div class="flex items-center gap-1.5">
      <Button size="sm" onclick={() => void exportDict("json")}><Download size={12} /> JSON</Button>
      <Button size="sm" onclick={() => void exportDict("csv")}><Download size={12} /> CSV</Button>
      <Button size="sm" onclick={() => void importFromClipboard("json")}><Upload size={12} /> Import JSON</Button>
    </div>
  </header>

  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <div class="grid grid-cols-1 gap-2.5 md:grid-cols-3">
      <input
        type="text"
        bind:value={phrase}
        placeholder="Spoken / target term (e.g. TinyASR)"
        class="rounded-lg border border-border bg-bg px-3 py-1.5 text-xs"
      />
      <input
        type="text"
        bind:value={replacement}
        placeholder="Formatted replacement (optional)"
        class="rounded-lg border border-border bg-bg px-3 py-1.5 text-xs"
      />
      <input
        type="text"
        bind:value={languageCode}
        placeholder="Language scope (e.g. en, blank = all)"
        class="rounded-lg border border-border bg-bg px-3 py-1.5 text-xs"
      />
    </div>
    <div class="flex flex-wrap items-center justify-between gap-3 text-xs">
      <div class="flex flex-wrap items-center gap-4">
        <label class="flex items-center gap-2">
          <Switch bind:checked={enableBias} onCheckedChange={(v) => (enableBias = v)} />
          <span>Context Bias (ASR)</span>
        </label>
        <label class="flex items-center gap-2">
          <Switch bind:checked={enableReplace} onCheckedChange={(v) => (enableReplace = v)} />
          <span>Post-Replace (Custom mode)</span>
        </label>
        <label class="flex items-center gap-2">
          <Switch bind:checked={caseSensitive} onCheckedChange={(v) => (caseSensitive = v)} />
          <span>Case sensitive</span>
        </label>
      </div>
      <Button variant="primary" size="sm" onclick={addEntry}><Plus size={13} /> Add Entry</Button>
    </div>
  </div>

  <div class="flex items-center gap-2 rounded-lg border border-border bg-surface px-3 py-1.5">
    <Search size={13} class="text-fg-muted" />
    <input
      type="text"
      bind:value={query}
      placeholder="Filter dictionary entries…"
      class="w-full bg-transparent text-xs outline-none"
    />
  </div>

  <div class="rounded-xl border border-border bg-surface divide-y divide-border">
    {#if filtered.length === 0}
      <p class="p-4 text-xs text-fg-muted">No matching dictionary entries.</p>
    {:else}
      {#each filtered as entry}
        <div class="flex items-center justify-between gap-3 p-3 text-xs">
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="font-medium">{entry.phrase}</span>
              {#if entry.replacement !== entry.phrase}
                <span class="text-fg-muted">→ {entry.replacement}</span>
              {/if}
              {#if entry.languageCode}
                <Badge>{entry.languageCode}</Badge>
              {/if}
            </div>
            <div class="mt-1 flex gap-1.5">
              {#if entry.enableContextBiasing}<Badge tone="accent">ASR Bias</Badge>{/if}
              {#if entry.enablePostReplace}<Badge>Post-Replace</Badge>{/if}
            </div>
          </div>
          <Button
            size="sm"
            variant="ghost"
            aria-label={store.t("deleteAria")}
            title={store.t("deleteAria")}
            onclick={async () => {
              await api.deleteDictionaryEntry(entry.id);
              store.dictionary = await api.listDictionary();
            }}
          >
            <Trash2 size={13} />
          </Button>
        </div>
      {/each}
    {/if}
  </div>
</section>
