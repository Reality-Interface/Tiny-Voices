<script lang="ts">
  import { Dialog } from "bits-ui";
  import { store, type NavTab } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import Search from "@lucide/svelte/icons/search";

  let query = $state("");
  let searchEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (store.commandPaletteOpen && searchEl) {
      queueMicrotask(() => searchEl?.focus());
    }
  });

  const actions: { label: string; hint: string; run: () => void }[] = [
    { label: "Start / Stop Dictation", hint: "Voice", run: () => void toggleDictation() },
    { label: "Go to Overview", hint: "Nav", run: () => go("overview") },
    { label: "Go to History & Studio", hint: "Nav", run: () => go("history") },
    { label: "Go to Transcribe Files", hint: "Nav", run: () => go("files") },
    { label: "Go to Personal Dictionary", hint: "Nav", run: () => go("dictionary") },
    { label: "Go to Voice Snippets", hint: "Nav", run: () => go("snippets") },
    { label: "Go to Language Packs", hint: "Nav", run: () => go("packs") },
    { label: "Go to App Profiles", hint: "Nav", run: () => go("profiles") },
    { label: "Go to Settings", hint: "Nav", run: () => go("settings") },
    {
      label: "Toggle Privacy Mode",
      hint: "Privacy",
      run: () => void store.saveSettings({ ...store.settings, privacyMode: !store.settings.privacyMode }),
    },
  ];

  const filtered = $derived(
    actions.filter((a) => a.label.toLowerCase().includes(query.trim().toLowerCase()))
  );

  function go(tab: NavTab) {
    store.activeTab = tab;
    store.commandPaletteOpen = false;
  }

  async function toggleDictation() {
    store.commandPaletteOpen = false;
    if (["loading_model", "listening", "speech_detected", "processing"].includes(store.dictation.state)) {
      await api.stopDictation();
    } else {
      await api.startDictation();
    }
  }
</script>

<Dialog.Root bind:open={store.commandPaletteOpen}>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-40 bg-black/40 backdrop-blur-[1px]" />
    <Dialog.Content
      class="fixed left-1/2 top-24 z-50 w-full max-w-md -translate-x-1/2 rounded-xl border border-border bg-surface p-2 shadow-lg"
    >
      <div class="flex items-center gap-2 border-b border-border px-2.5 pb-2">
        <Search size={14} class="text-fg-muted" />
        <input
          bind:this={searchEl}
          type="text"
          bind:value={query}
          placeholder="Type a view or command…"
          class="w-full bg-transparent text-xs text-fg outline-none placeholder:text-fg-muted"
        />
      </div>
      <div class="mt-1.5 max-h-64 overflow-y-auto">
        {#each filtered as action}
          <button
            type="button"
            onclick={() => {
              action.run();
              store.commandPaletteOpen = false;
            }}
            class="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-xs hover:bg-surface-2 cursor-pointer"
          >
            <span>{action.label}</span>
            <span class="text-[11px] text-fg-muted">{action.hint}</span>
          </button>
        {/each}
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
