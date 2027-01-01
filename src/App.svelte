<script lang="ts">
  import Sidebar from "$lib/components/Sidebar.svelte";
  import CommandPalette from "$lib/components/CommandPalette.svelte";
  import OnboardingFlow from "$lib/components/OnboardingFlow.svelte";
  import OverviewView from "$lib/views/OverviewView.svelte";
  import HistoryStudioView from "$lib/views/HistoryStudioView.svelte";
  import TranscribeFilesView from "$lib/views/TranscribeFilesView.svelte";
  import DictionaryView from "$lib/views/DictionaryView.svelte";
  import SnippetsView from "$lib/views/SnippetsView.svelte";
  import LanguagePacksView from "$lib/views/LanguagePacksView.svelte";
  import AppProfilesView from "$lib/views/AppProfilesView.svelte";
  import SettingsView from "$lib/views/SettingsView.svelte";
  import { store } from "$lib/stores/app.svelte";
  import { onMount } from "svelte";

  onMount(() => {
    void store.bootstrap();

    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        store.commandPaletteOpen = !store.commandPaletteOpen;
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });
</script>

{#if !store.settings.onboardingCompleted}
  <OnboardingFlow />
{:else}
  <div class="flex h-screen w-screen overflow-hidden bg-bg text-fg">
    <Sidebar />

    <main class="flex-1 overflow-y-auto p-6">
      <div class="mx-auto max-w-5xl">
        {#if store.activeTab === "overview"}
          <OverviewView />
        {:else if store.activeTab === "history"}
          <HistoryStudioView />
        {:else if store.activeTab === "files"}
          <TranscribeFilesView />
        {:else if store.activeTab === "dictionary"}
          <DictionaryView />
        {:else if store.activeTab === "snippets"}
          <SnippetsView />
        {:else if store.activeTab === "packs"}
          <LanguagePacksView />
        {:else if store.activeTab === "profiles"}
          <AppProfilesView />
        {:else}
          <SettingsView />
        {/if}
      </div>
    </main>
  </div>
{/if}

<CommandPalette />

{#if store.toast}
  <div
    role="status"
    class="fixed bottom-4 right-4 z-50 rounded-lg border px-3.5 py-2 text-xs shadow-md {store.toast.kind === 'error'
      ? 'border-dashed border-fg bg-surface text-fg font-medium'
      : 'border-border bg-surface text-fg'}"
  >
    {store.toast.message}
  </div>
{/if}
