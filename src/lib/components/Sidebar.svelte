<script lang="ts">
  import BrandLogo from "./BrandLogo.svelte";
  import { APP_VERSION, resolveEffectiveTheme, store, type NavTab } from "$lib/stores/app.svelte";
  import type { MessageKey } from "$lib/i18n";
  import BookText from "@lucide/svelte/icons/book-text";
  import FileAudio from "@lucide/svelte/icons/file-audio";
  import Globe from "@lucide/svelte/icons/globe";
  import History from "@lucide/svelte/icons/history";
  import Layers from "@lucide/svelte/icons/layers";
  import LayoutDashboard from "@lucide/svelte/icons/layout-dashboard";
  import Moon from "@lucide/svelte/icons/moon";
  import Settings from "@lucide/svelte/icons/settings";
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import Search from "@lucide/svelte/icons/search";
  import Sun from "@lucide/svelte/icons/sun";

  const navItems: { id: NavTab; labelKey: MessageKey; icon: typeof LayoutDashboard }[] = [
    { id: "overview", labelKey: "navOverview", icon: LayoutDashboard },
    { id: "history", labelKey: "navHistory", icon: History },
    { id: "files", labelKey: "navFiles", icon: FileAudio },
    { id: "dictionary", labelKey: "navDictionary", icon: BookText },
    { id: "snippets", labelKey: "navSnippets", icon: Sparkles },
    { id: "packs", labelKey: "navPacks", icon: Globe },
    { id: "profiles", labelKey: "navProfiles", icon: Layers },
    { id: "settings", labelKey: "navSettings", icon: Settings },
  ];

  const isLight = $derived(resolveEffectiveTheme(store.settings.theme) === "light");
</script>

<aside
  aria-label={store.t("navAria")}
  class="flex h-full w-56 shrink-0 flex-col border-r border-border bg-surface px-3 py-4"
>
  <div class="mb-4 flex items-center justify-between gap-2 px-2">
    <div class="flex min-w-0 items-center gap-2.5">
      <div class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-border bg-surface-2 text-fg">
        <BrandLogo size={20} ariaLabel={store.t("emblemAria")} />
      </div>
      <div class="min-w-0">
        <div class="flex items-center gap-1.5">
          <span class="truncate text-sm font-semibold tracking-tight">{store.t("appName")}</span>
          <span class="rounded border border-border bg-surface-2 px-1 py-0.5 font-mono text-[9px] text-fg-muted">
            v{APP_VERSION}
          </span>
        </div>
        <div class="truncate text-[11px] text-fg-muted">{store.t("offlineEngine")}</div>
      </div>
    </div>

    <button
      type="button"
      onclick={() => void store.cycleTheme()}
      aria-label={store.t("cycleThemeAria")}
      title={store.t("cycleThemeAria")}
      class="flex h-7 w-7 shrink-0 items-center justify-center rounded-md border border-border bg-bg text-fg-muted hover:bg-surface-2 hover:text-fg transition-colors cursor-pointer"
    >
      {#if isLight}
        <Moon size={13} />
      {:else}
        <Sun size={13} />
      {/if}
    </button>
  </div>

  <button
    type="button"
    onclick={() => (store.commandPaletteOpen = true)}
    aria-label={store.t("quickJumpAria")}
    title={store.t("quickJumpAria")}
    class="mb-3 flex items-center justify-between rounded-lg border border-border bg-bg px-2.5 py-1.5 text-xs text-fg-muted hover:text-fg transition-colors cursor-pointer"
  >
    <span class="flex items-center gap-2">
      <Search size={13} />
      {store.t("quickJump")}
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
        <span>{store.t(item.labelKey)}</span>
      </button>
    {/each}
  </nav>

  <div class="mt-auto space-y-2 border-t border-border pt-3 px-1">
    <div class="flex items-center justify-between text-[11px] text-fg-muted">
      <span class="flex items-center gap-1.5">
        <ShieldCheck size={13} class={store.settings.privacyMode ? "text-accent" : "text-fg-muted"} />
        {store.settings.privacyMode ? store.t("privacyModeOn") : store.t("onDevice100")}
      </span>
      <span class="font-mono text-[10px]">v{APP_VERSION}</span>
    </div>
  </div>
</aside>
