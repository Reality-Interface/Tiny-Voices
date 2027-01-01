<script lang="ts">
  import BrandLogo from "./BrandLogo.svelte";
  import { store, type NavTab } from "$lib/stores/app.svelte";
  import Activity from "@lucide/svelte/icons/activity";
  import BookText from "@lucide/svelte/icons/book-text";
  import FileAudio from "@lucide/svelte/icons/file-audio";
  import Globe from "@lucide/svelte/icons/globe";
  import History from "@lucide/svelte/icons/history";
  import Layers from "@lucide/svelte/icons/layers";
  import Settings from "@lucide/svelte/icons/settings";
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import Search from "@lucide/svelte/icons/search";

  const navItems: { id: NavTab; label: string; icon: typeof Activity }[] = [
    { id: "overview", label: "Overview", icon: Activity },
    { id: "history", label: "History & Studio", icon: History },
    { id: "files", label: "Transcribe files", icon: FileAudio },
    { id: "dictionary", label: "Dictionary", icon: BookText },
    { id: "snippets", label: "Snippets", icon: Sparkles },
    { id: "packs", label: "Language packs", icon: Globe },
    { id: "profiles", label: "App profiles", icon: Layers },
    { id: "settings", label: "Settings", icon: Settings },
  ];
</script>

<aside
  aria-label="Primary navigation"
  class="flex h-full w-56 shrink-0 flex-col border-r border-border bg-surface px-3 py-4"
>
  <div class="mb-4 flex items-center gap-2.5 px-2">
    <div class="flex h-8 w-8 items-center justify-center rounded-lg border border-border bg-surface-2 text-fg">
      <BrandLogo size={20} />
    </div>
    <div class="min-w-0">
      <div class="truncate text-sm font-semibold tracking-tight">Tiny Voices</div>
      <div class="truncate text-[11px] text-fg-muted">Offline speech engine</div>
    </div>
  </div>

  <button
    type="button"
    onclick={() => (store.commandPaletteOpen = true)}
    class="mb-3 flex items-center justify-between rounded-lg border border-border bg-bg px-2.5 py-1.5 text-xs text-fg-muted hover:text-fg transition-colors cursor-pointer"
  >
    <span class="flex items-center gap-2">
      <Search size={13} />
      Quick jump
    </span>
    <kbd class="rounded border border-border bg-surface px-1.5 py-0.5 font-mono text-[10px]">Ctrl K</kbd>
  </button>

  <nav class="flex flex-1 flex-col gap-0.5">
    {#each navItems as item}
      <button
        type="button"
        onclick={() => (store.activeTab = item.id)}
        aria-current={store.activeTab === item.id ? "page" : undefined}
        class="flex items-center gap-2.5 rounded-lg border px-2.5 py-2 text-xs font-medium transition-colors duration-150 cursor-pointer {store.activeTab === item.id
          ? 'border-border bg-surface-2 text-fg font-semibold'
          : 'border-transparent text-fg-muted hover:bg-surface-2 hover:text-fg'}"
      >
        <item.icon size={15} />
        <span>{item.label}</span>
      </button>
    {/each}
  </nav>

  <div class="mt-auto space-y-2 border-t border-border pt-3 px-1">
    <div class="flex items-center justify-between text-[11px] text-fg-muted">
      <span class="flex items-center gap-1.5">
        <ShieldCheck size={13} class={store.settings.privacyMode ? "text-accent" : "text-fg-muted"} />
        {store.settings.privacyMode ? "Privacy mode ON" : "100% On-Device"}
      </span>
      <span class="font-mono text-[10px]">v{store.engineStatus?.tinyasrVersion ?? 10}</span>
    </div>
  </div>
</aside>
