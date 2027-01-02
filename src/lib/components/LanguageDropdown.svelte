<script lang="ts">
  import { formatShortLangCode, getSpeechLanguageMeta } from "$lib/i18n/speechNames";
  import Check from "@lucide/svelte/icons/check";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import Search from "@lucide/svelte/icons/search";
  import Sparkles from "@lucide/svelte/icons/sparkles";

  interface Props {
    /** Installed ISO/script language codes, e.g. `["en", "de", "ta"]`. */
    languages: string[];
    /** Selected manual code or `null` when Auto-detect (TinyLID) is active. */
    value: string | null;
    /** Currently detected/active spoken language (shown as subtle sub-badge when in Auto mode). */
    detectedLanguage?: string | null;
    ariaLabel: string;
    autoLabel: string;
    searchPlaceholder: string;
    emptyLabel: string;
    compact?: boolean;
    onDark?: boolean;
    direction?: "up" | "down";
    onOpenChange?: (open: boolean) => void;
    onSearchFocusChange?: (focused: boolean) => void;
    onSelect: (code: string | null) => void | Promise<void>;
  }

  let {
    languages,
    value,
    detectedLanguage = null,
    ariaLabel,
    autoLabel,
    searchPlaceholder,
    emptyLabel,
    compact = false,
    onDark = true,
    direction = "down",
    onOpenChange,
    onSearchFocusChange,
    onSelect,
  }: Props = $props();

  let open = $state(false);
  let query = $state("");
  let containerEl: HTMLDivElement | undefined = $state();
  let searchEl: HTMLInputElement | undefined = $state();

  const uniqueLanguages = $derived(
    Array.from(new Set(languages.map((l) => l.trim()).filter(Boolean))),
  );

  const filteredItems = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return uniqueLanguages
      .map((code) => ({
        code,
        meta: getSpeechLanguageMeta(code),
        selected: value?.toLowerCase() === code.toLowerCase(),
      }))
      .filter(
        ({ meta }) =>
          !q ||
          meta.code.toLowerCase().includes(q) ||
          meta.shortCode.toLowerCase().includes(q) ||
          meta.fullName.toLowerCase().includes(q),
      );
  });

  const activeMeta = $derived(
    value ? getSpeechLanguageMeta(value) : getSpeechLanguageMeta("auto"),
  );
  const detectedShort = $derived(detectedLanguage ? formatShortLangCode(detectedLanguage) : null);

  function setOpen(next: boolean) {
    if (open === next) return;
    open = next;
    if (!next) {
      query = "";
      onSearchFocusChange?.(false);
    }
    onOpenChange?.(next);
  }

  async function choose(code: string | null) {
    setOpen(false);
    await onSelect(code);
  }

  function handleWindowPointerDown(e: PointerEvent) {
    if (!open || !containerEl) return;
    if (!containerEl.contains(e.target as Node)) {
      setOpen(false);
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === "Escape") {
      e.preventDefault();
      setOpen(false);
    } else if (e.key === "Enter" && document.activeElement === searchEl) {
      e.preventDefault();
      if (filteredItems.length > 0) {
        void choose(filteredItems[0].code);
      } else if (!query.trim()) {
        void choose(null);
      }
    }
  }
</script>

<svelte:window onpointerdown={handleWindowPointerDown} onkeydown={handleKeyDown} />

<div bind:this={containerEl} class="relative {compact ? 'inline-block' : 'w-full'}">
  {#if compact}
    <button
      type="button"
      aria-label={ariaLabel}
      aria-expanded={open}
      aria-haspopup="listbox"
      onclick={() => setOpen(!open)}
      class="inline-flex items-center gap-1 rounded border px-1.5 py-0.5 font-mono text-[10px] transition-colors cursor-pointer {onDark
        ? 'border-white/15 bg-white/10 text-white hover:bg-white/20'
        : 'border-neutral-300 bg-neutral-100 text-neutral-900 hover:bg-neutral-200'}"
    >
      <span class="uppercase font-semibold">
        {value === null ? (detectedShort ? `AUTO·${detectedShort}` : "AUTO") : activeMeta.shortCode}
      </span>
      <ChevronDown size={10} class="opacity-75 transition-transform duration-150 {open ? 'rotate-180' : ''}" />
    </button>
  {:else}
    <button
      type="button"
      aria-label={ariaLabel}
      aria-expanded={open}
      aria-haspopup="listbox"
      onclick={() => setOpen(!open)}
      class="flex w-full items-center justify-between gap-2 rounded-lg border border-border bg-bg px-2.5 py-1.5 text-left text-xs text-fg hover:border-fg-muted/50 transition-colors cursor-pointer"
    >
      <span class="flex min-w-0 items-center gap-2">
        <span class="shrink-0 rounded border border-border bg-surface px-1.5 py-0.5 font-mono text-[10px] font-semibold uppercase text-fg">
          {value === null ? "AUTO" : activeMeta.shortCode}
        </span>
        <span class="truncate font-medium">
          {value === null ? autoLabel : activeMeta.fullName}
        </span>
        {#if value === null && detectedShort}
          <span class="shrink-0 font-mono text-[10px] text-fg-muted">({detectedShort})</span>
        {/if}
      </span>
      <ChevronDown size={13} class="shrink-0 text-fg-muted transition-transform duration-150 {open ? 'rotate-180' : ''}" />
    </button>
  {/if}

  {#if open}
    <div
      role="listbox"
      aria-label={ariaLabel}
      class="z-50 overflow-hidden rounded-xl border shadow-xl transition-all duration-150 {compact
        ? onDark
          ? 'fixed left-2 right-2 bottom-[56px] border-white/20 bg-neutral-950/98 text-white'
          : 'fixed left-2 right-2 bottom-[56px] border-neutral-300 bg-white/98 text-neutral-950'
        : direction === 'up'
          ? 'absolute bottom-full left-0 right-0 mb-1.5 border-border bg-surface text-fg'
          : 'absolute left-0 right-0 top-full mt-1.5 border-border bg-surface text-fg'}"
    >
      <div
        class="flex items-center gap-1.5 border-b px-2.5 py-1.5 {compact
          ? onDark
            ? 'border-white/12'
            : 'border-neutral-200'
          : 'border-border'}"
      >
        <Search size={12} class="shrink-0 opacity-60" />
        <input
          bind:this={searchEl}
          type="text"
          bind:value={query}
          aria-label={searchPlaceholder}
          placeholder={searchPlaceholder}
          onfocus={() => onSearchFocusChange?.(true)}
          onpointerdown={() => onSearchFocusChange?.(true)}
          class="w-full bg-transparent text-[11px] outline-none placeholder:opacity-55"
        />
      </div>

      <div class="{compact ? 'max-h-[136px]' : 'max-h-56'} overflow-y-auto p-1 space-y-0.5">
        <button
          type="button"
          role="option"
          aria-selected={value === null}
          onclick={() => void choose(null)}
          class="flex w-full items-center justify-between gap-2 rounded-lg px-2 py-1.5 text-left text-[11px] transition-colors cursor-pointer {value === null
            ? compact && onDark
              ? 'bg-white/15 font-semibold'
              : compact
                ? 'bg-neutral-200 font-semibold'
                : 'bg-surface-2 font-semibold'
            : compact && onDark
              ? 'hover:bg-white/10'
              : compact
                ? 'hover:bg-neutral-100'
                : 'hover:bg-surface-2/70'}"
        >
          <span class="flex min-w-0 items-center gap-1.5">
            <span
              class="inline-flex items-center gap-0.5 rounded border px-1 py-0.5 font-mono text-[9px] font-semibold uppercase {compact && onDark
                ? 'border-white/20 bg-white/10 text-white'
                : compact
                  ? 'border-neutral-300 bg-neutral-100 text-neutral-900'
                  : 'border-border bg-bg text-fg'}"
            >
              <Sparkles size={9} />
              AUTO
            </span>
            <span class="truncate">{autoLabel}</span>
          </span>
          {#if value === null}
            <Check size={12} class="shrink-0" />
          {/if}
        </button>

        {#if filteredItems.length === 0}
          <div class="px-2 py-3 text-center text-[11px] opacity-60">
            {emptyLabel}
          </div>
        {:else}
          {#each filteredItems as item}
            <button
              type="button"
              role="option"
              aria-selected={item.selected}
              onclick={() => void choose(item.code)}
              class="flex w-full items-center justify-between gap-2 rounded-lg px-2 py-1.5 text-left text-[11px] transition-colors cursor-pointer {item.selected
                ? compact && onDark
                  ? 'bg-white/15 font-semibold'
                  : compact
                    ? 'bg-neutral-200 font-semibold'
                    : 'bg-surface-2 font-semibold'
                : compact && onDark
                  ? 'hover:bg-white/10'
                  : compact
                    ? 'hover:bg-neutral-100'
                    : 'hover:bg-surface-2/70'}"
            >
              <span class="flex min-w-0 items-center gap-1.5">
                <span
                  class="shrink-0 rounded border px-1 py-0.5 font-mono text-[9px] font-semibold uppercase {compact && onDark
                    ? 'border-white/20 bg-white/10 text-white'
                    : compact
                      ? 'border-neutral-300 bg-neutral-100 text-neutral-900'
                      : 'border-border bg-bg text-fg'}"
                >
                  {item.meta.shortCode}
                </span>
                <span class="truncate">{item.meta.fullName}</span>
              </span>
              {#if item.selected}
                <Check size={12} class="shrink-0" />
              {/if}
            </button>
          {/each}
        {/if}
      </div>
    </div>
  {/if}
</div>
