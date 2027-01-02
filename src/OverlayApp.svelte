<script lang="ts">
  import LanguageDropdown from "$lib/components/LanguageDropdown.svelte";
  import WaveformMeter from "$lib/components/WaveformMeter.svelte";
  import { api } from "$lib/api/client";
  import { translate, type MessageKey } from "$lib/i18n";
  import { resolveEffectiveTheme } from "$lib/stores/app.svelte";
  import { formatDuration } from "$lib/utils";
  import type { DictationSnapshot } from "$lib/api/types";
  import { onMount } from "svelte";
  import Check from "@lucide/svelte/icons/check";
  import Loader2 from "@lucide/svelte/icons/loader-circle";
  import Mic from "@lucide/svelte/icons/mic";
  import Square from "@lucide/svelte/icons/square";
  import X from "@lucide/svelte/icons/x";
  import AlertCircle from "@lucide/svelte/icons/circle-alert";

  let uiLocale = $state("en");
  let isDark = $state(true);
  let manualLang = $state<string | null>(null);
  let installedLangs = $state<string[]>(["en"]);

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

  function tt(key: MessageKey): string {
    return translate(uiLocale, key);
  }

  function applyOverlaySettings(s: {
    theme: "system" | "light" | "dark" | "high_contrast";
    uiLocale?: string;
    manualLanguage?: string | null;
  }) {
    isDark = resolveEffectiveTheme(s.theme) !== "light";
    uiLocale = s.uiLocale || "en";
    manualLang = s.manualLanguage ?? null;
  }

  async function refreshPacks() {
    try {
      const packs = await api.listLanguagePacks();
      const codes = packs
        .filter((p) => p.installed && !p.isHelper)
        .flatMap((p) => p.languages);
      installedLangs = codes.length > 0 ? Array.from(new Set(codes)) : ["en"];
    } catch {
      installedLangs = ["en"];
    }
  }

  async function selectOverlayLanguage(code: string | null) {
    try {
      await api.switchLiveLanguage(code ?? "auto");
      manualLang = code;
      if (code) {
        snap = { ...snap, detectedLanguage: code };
      }
    } catch {
      // Preserve active session safely if requested pack is missing.
    }
  }

  function handleDropdownOpenChange(open: boolean) {
    if (open) {
      void refreshPacks();
      void api.setOverlayExpanded(true, 236).catch(() => {});
    } else {
      void api.setOverlaySearchFocus(false).catch(() => {});
      void api.setOverlayExpanded(false, 52).catch(() => {});
    }
  }

  function handleSearchFocusChange(focused: boolean) {
    void api.setOverlaySearchFocus(focused).catch(() => {});
  }

  onMount(() => {
    void api.getDictationSnapshot().then((s) => (snap = s));
    void api.getSettings().then(applyOverlaySettings);
    void refreshPacks();
    let unlistenState: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;
    void api.onDictationState((s) => (snap = s)).then((fn) => (unlistenState = fn));
    void api.onSettingsUpdated(applyOverlaySettings).then((fn) => (unlistenSettings = fn));
    return () => {
      unlistenState?.();
      unlistenSettings?.();
    };
  });

  const active = $derived(
    ["loading_model", "listening", "speech_detected", "processing"].includes(snap.state),
  );
  const label = $derived(
    snap.state === "loading_model"
      ? tt("popupStateLoad")
      : snap.state === "listening"
        ? tt("popupStateMic")
        : snap.state === "speech_detected"
          ? tt("popupStateLive")
          : snap.state === "processing"
            ? tt("popupStateWait")
            : snap.state === "ready_to_insert"
              ? tt("popupStateReady")
              : snap.state === "completed"
                ? tt("popupStateDone")
                : snap.state === "error"
                  ? tt("popupStateErr")
                  : "",
  );
</script>

<div class="flex h-screen w-[240px] flex-col justify-end overflow-visible bg-transparent">
  <div
    class="flex h-[52px] w-[240px] shrink-0 items-center justify-between gap-2 rounded-full border px-3 shadow-lg transition-colors duration-150 {isDark
      ? 'border-white/20 bg-black/95 text-white'
      : 'border-neutral-300 bg-white/95 text-neutral-950'}"
  >
    <div class="flex items-center gap-2 min-w-0">
      <span
        class="relative flex h-6 w-6 shrink-0 items-center justify-center rounded-full {snap.state === 'error'
          ? isDark
            ? 'border border-dashed border-white/70 bg-white/10 text-white'
            : 'border border-dashed border-neutral-800 bg-neutral-100 text-neutral-900'
          : active
            ? isDark
              ? 'bg-white text-black'
              : 'bg-neutral-950 text-white'
            : isDark
              ? 'bg-white/12 text-neutral-200'
              : 'bg-neutral-200 text-neutral-800'}"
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

      <WaveformMeter
        rms={snap.rmsLevel}
        active={active}
        bars={6}
        compact={true}
        onDark={isDark}
        ariaLabel={tt("waveformAria")}
      />
    </div>

    <div class="flex items-center gap-1.5 text-[11px]">
      <LanguageDropdown
        languages={installedLangs}
        value={manualLang}
        detectedLanguage={snap.detectedLanguage}
        ariaLabel={tt("popupSwitchLangAria")}
        autoLabel={tt("autoDetectLabel")}
        searchPlaceholder={tt("searchLanguagePlaceholder")}
        emptyLabel={tt("noMatchingLanguages")}
        compact={true}
        onDark={isDark}
        direction="up"
        onOpenChange={handleDropdownOpenChange}
        onSearchFocusChange={handleSearchFocusChange}
        onSelect={selectOverlayLanguage}
      />
      <span class="font-mono text-[10px] {isDark ? 'text-neutral-300' : 'text-neutral-600'}">
        {formatDuration(snap.durationMs)}
      </span>
    </div>

    <div class="flex items-center gap-1">
      {#if active}
        <button
          type="button"
          aria-label={tt("popupStopAria")}
          title={tt("popupStopAria")}
          onclick={() => void api.stopDictation()}
          class="flex h-6 w-6 items-center justify-center rounded-full transition-colors cursor-pointer {isDark
            ? 'bg-white text-black hover:bg-neutral-200'
            : 'bg-neutral-950 text-white hover:bg-neutral-800'}"
        >
          <Square size={10} />
        </button>
        <button
          type="button"
          aria-label={tt("popupCancelAria")}
          title={tt("popupCancelAria")}
          onclick={() => void api.cancelDictation()}
          class="flex h-6 w-6 items-center justify-center rounded-full transition-colors cursor-pointer {isDark
            ? 'bg-white/12 text-neutral-300 hover:bg-white/25 hover:text-white'
            : 'bg-neutral-200 text-neutral-700 hover:bg-neutral-300 hover:text-black'}"
        >
          <X size={11} />
        </button>
      {:else if snap.state === "ready_to_insert" || snap.state === "error"}
        <button
          type="button"
          aria-label={tt("popupDismissAria")}
          title={tt("popupDismissAria")}
          onclick={() => void api.dismissOverlay()}
          class="flex h-6 w-6 items-center justify-center rounded-full transition-colors cursor-pointer {isDark
            ? 'bg-white/12 text-neutral-300 hover:bg-white/25 hover:text-white'
            : 'bg-neutral-200 text-neutral-700 hover:bg-neutral-300 hover:text-black'}"
        >
          <X size={11} />
        </button>
      {/if}
    </div>
  </div>
</div>
