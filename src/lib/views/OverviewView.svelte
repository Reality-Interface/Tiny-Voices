<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import LanguageDropdown from "$lib/components/LanguageDropdown.svelte";
  import WaveformMeter from "$lib/components/WaveformMeter.svelte";
  import { store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import { formatDuration, formatShortcutFromEvent } from "$lib/utils";
  import Check from "@lucide/svelte/icons/check";
  import Copy from "@lucide/svelte/icons/copy";
  import Mic from "@lucide/svelte/icons/mic";
  import Square from "@lucide/svelte/icons/square";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import X from "@lucide/svelte/icons/x";
  import AlertTriangle from "@lucide/svelte/icons/triangle-alert";
  import Cpu from "@lucide/svelte/icons/cpu";
  import Globe from "@lucide/svelte/icons/globe";
  import Keyboard from "@lucide/svelte/icons/keyboard";

  let shortcutInput = $state(store.settings.shortcutDictate);
  let shortcutError = $state<string | null>(null);
  let recordingShortcut = $state(false);
  let copiedJustNow = $state(false);

  const isActive = $derived(
    ["loading_model", "listening", "speech_detected", "processing"].includes(
      store.dictation.state
    )
  );

  const stateLabels = $derived<Record<string, string>>({
    idle: store.t("stateIdle"),
    loading_model: store.t("stateLoading"),
    listening: store.t("stateListening"),
    speech_detected: store.t("stateSpeech"),
    processing: store.t("stateProcessing"),
    ready_to_insert: store.t("stateReadyInsert"),
    completed: store.t("stateCompleted"),
    error: store.t("stateError"),
  });

  async function toggleRecording() {
    try {
      if (isActive) {
        await api.stopDictation();
      } else {
        await api.startDictation();
      }
    } catch (err) {
      store.notify(String(err), "error");
    }
  }

  async function applyShortcut() {
    shortcutError = null;
    const ok = await store.saveSettings({
      ...store.settings,
      shortcutDictate: shortcutInput.trim(),
    });
    if (!ok) {
      shortcutError = "Shortcut registration failed or conflicted with another app.";
    } else {
      store.notify(`Global shortcut updated to ${shortcutInput.trim()}`);
    }
  }

  function handleShortcutKey(e: KeyboardEvent) {
    if (!recordingShortcut) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      recordingShortcut = false;
      shortcutInput = store.settings.shortcutDictate;
      return;
    }
    const combo = formatShortcutFromEvent(e);
    if (combo) {
      shortcutInput = combo;
      recordingShortcut = false;
      void applyShortcut();
    }
  }

  async function copyTranscriptNow() {
    await api.copyLastTranscript();
    copiedJustNow = true;
    store.notify("Copied transcript");
    setTimeout(() => (copiedJustNow = false), 1400);
  }
</script>

<section class="space-y-5">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-lg font-semibold tracking-tight">{store.t("navOverview")}</h1>
      <p class="text-xs text-fg-muted">
        {store.t("overviewDesc", {
          status: store.settings.strictOfflineMode ? store.t("statusStrictOffline") : store.t("statusReady"),
        })}
      </p>
    </div>

    <div class="flex items-center gap-2">
      {#if isActive}
        <Button
          variant="danger"
          aria-label={store.t("cancelDictationAria")}
          title={store.t("cancelDictationAria")}
          onclick={() => void api.cancelDictation()}
        >
          <X size={14} />
          {store.t("cancelBtn")}
        </Button>
      {/if}
      <Button variant="primary" onclick={toggleRecording}>
        {#if isActive}
          <Square size={13} />
          {store.t("stopDictationBtn")}
        {:else}
          <Mic size={14} />
          {store.t("startDictationBtn")}
        {/if}
      </Button>
    </div>
  </header>

  <!-- Primary live status & waveform card -->
  <div class="rounded-xl border border-border bg-surface p-4">
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div class="flex items-center gap-3">
        <WaveformMeter rms={store.dictation.rmsLevel} active={isActive} bars={14} />
        <div>
          <div class="flex items-center gap-2">
            <Badge tone={store.dictation.state === "error" ? "danger" : isActive ? "accent" : "neutral"}>
              {stateLabels[store.dictation.state] ?? store.dictation.state}
            </Badge>
            {#if store.dictation.detectedLanguage}
              <Badge tone="neutral">
                {store.dictation.detectedLanguage}
                {#if store.dictation.languageConfidence != null && store.dictation.languageConfidence > 0}
                  · {Math.round(store.dictation.languageConfidence * 100)}%
                {/if}
              </Badge>
            {/if}
            {#if isActive}
              <span class="font-mono text-xs text-fg-muted">
                {formatDuration(store.dictation.durationMs)}
              </span>
            {/if}
          </div>
          {#if store.dictation.targetAppName}
            <p class="mt-1 text-[11px] text-fg-muted">
              Target window: <span class="font-medium text-fg">{store.dictation.targetAppName}</span>
            </p>
          {/if}
        </div>
      </div>

      <div class="flex items-center gap-2 text-xs text-fg-muted">
        {#if store.dictation.latencyMs != null}
          <span>Finalize {store.dictation.latencyMs} ms</span>
        {/if}
        {#if store.dictation.realTimeFactor != null}
          <span class="font-mono">({store.dictation.realTimeFactor.toFixed(2)}× RT)</span>
        {/if}
      </div>
    </div>

    {#if store.dictation.errorMessage}
      <div class="mt-3 flex items-center gap-2 rounded-lg border border-dashed border-fg/60 bg-surface-2 px-3 py-2 text-xs text-fg">
        <AlertTriangle size={14} />
        <span>{store.dictation.errorMessage}</span>
      </div>
    {/if}

    <!-- Live / Review transcript buffer -->
    <div class="mt-4 space-y-2">
      <div
        class="min-h-24 rounded-lg border border-border bg-bg p-3 leading-relaxed"
        style="font-size: var(--tv-transcript-size, 15px);"
      >
        {#if store.dictation.processedText || store.dictation.committedText || store.dictation.partialText}
          <span>{store.dictation.processedText || store.dictation.committedText}</span>
          {#if store.dictation.partialText}
            <span class="text-fg-muted italic">
              {(store.dictation.processedText || store.dictation.committedText) ? " " : ""}{store.dictation.partialText}
            </span>
          {/if}
        {:else}
          <span class="text-xs text-fg-muted">
            {store.t("dictationHintPrefix")}
            <kbd class="rounded border border-border bg-surface px-1.5 py-0.5 font-mono text-[11px]">{store.settings.shortcutDictate}</kbd>
            {store.t("dictationHintSuffix")}
          </span>
        {/if}
      </div>

      {#if store.dictation.processedText || store.dictation.state === "ready_to_insert"}
        <div class="flex flex-wrap items-center gap-2">
          {#if store.dictation.state === "ready_to_insert"}
            <Button variant="primary" size="sm" onclick={() => void api.confirmReviewInsert()}>
              <Check size={13} />
              {store.t("insertIntoAppBtn")}
            </Button>
          {/if}
          <Button size="sm" aria-label={store.t("copyAria")} title={store.t("copyAria")} onclick={() => void copyTranscriptNow()}>
            {#if copiedJustNow}<Check size={13} />{:else}<Copy size={13} />{/if}
            {copiedJustNow ? store.t("copiedBtn") : store.t("copyBtn")}
          </Button>
          <Button size="sm" onclick={() => void api.undoLastDictation()}>
            <Undo2 size={13} />
            {store.t("undoInsertionBtn")}
          </Button>
        </div>
      {/if}
    </div>
  </div>

  <!-- Quick controls grid -->
  <div class="grid grid-cols-1 gap-3 md:grid-cols-3">
    <div class="rounded-xl border border-border bg-surface p-3.5 space-y-2">
      <div class="flex items-center justify-between gap-2 text-xs font-medium">
        <span class="flex items-center gap-2">
          <Mic size={14} class="text-accent" />
          {store.t("microphoneLabel")}
        </span>
        <button
          type="button"
          aria-label={store.t("refreshAria")}
          title={store.t("refreshAria")}
          class="text-[11px] text-fg-muted hover:text-fg transition-colors cursor-pointer"
          onclick={() => void store.refreshEnvironment()}
        >
          {store.environmentLoading ? store.t("scanningLabel") : store.t("refreshBtn")}
        </button>
      </div>
      <select
        aria-label={store.t("microphoneLabel")}
        class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5 text-xs"
        value={store.settings.selectedMicId ?? ""}
        onchange={(e) =>
          void store.saveSettings({
            ...store.settings,
            selectedMicId: e.currentTarget.value || null,
          })}
      >
        <option value="">{store.t("systemDefaultShort")}</option>
        {#each store.microphones as mic}
          <option value={mic.id}>{mic.name}</option>
        {/each}
      </select>
    </div>

    <div class="rounded-xl border border-border bg-surface p-3.5 space-y-2">
      <div class="flex items-center gap-2 text-xs font-medium">
        <Globe size={14} class="text-accent" />
        {store.t("recognitionLangLabel")}
      </div>
      <LanguageDropdown
        languages={store.packs.filter((p) => p.installed && !p.isHelper).flatMap((p) => p.languages)}
        value={store.settings.manualLanguage}
        detectedLanguage={store.dictation.detectedLanguage}
        ariaLabel={store.t("recognitionLangLabel")}
        autoLabel={store.t("autoDetectLabel")}
        searchPlaceholder={store.t("searchLanguagePlaceholder")}
        emptyLabel={store.t("noMatchingLanguages")}
        onSelect={async (code) => {
          try {
            await api.switchLiveLanguage(code ?? "auto");
          } catch (err) {
            store.notify(String(err), "error");
          }
        }}
      />
    </div>

    <div class="rounded-xl border border-border bg-surface p-3.5 space-y-2">
      <div class="flex items-center gap-2 text-xs font-medium">
        <Keyboard size={14} class="text-accent" />
        {store.t("globalShortcutLabel")}
      </div>
      <div class="flex gap-1.5">
        <input
          type="text"
          aria-label={store.t("globalShortcutLabel")}
          bind:value={shortcutInput}
          onkeydown={handleShortcutKey}
          placeholder={recordingShortcut ? store.t("pressKeysPlaceholder") : "CmdOrCtrl+Shift+Space"}
          class="min-w-0 flex-1 rounded-lg border bg-bg px-2.5 py-1.5 font-mono text-xs {recordingShortcut
            ? 'border-fg ring-1 ring-fg'
            : 'border-border'}"
        />
        <Button
          size="sm"
          variant={recordingShortcut ? "primary" : "secondary"}
          onclick={() => (recordingShortcut = !recordingShortcut)}
        >
          {recordingShortcut ? store.t("keysRecordingBtn") : store.t("recordBtn")}
        </Button>
        <Button size="sm" onclick={applyShortcut}>{store.t("applyBtn")}</Button>
      </div>
      {#if shortcutError}
        <p class="text-[11px] font-medium text-fg">{shortcutError}</p>
      {/if}
    </div>
  </div>

  <!-- Local Engine Status -->
  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-2 text-xs font-medium">
        <Cpu size={14} class="text-accent" />
        {store.t("localEngineStatusHeading")}
      </div>
      <span class="text-[11px] text-fg-muted">
        TinyASR v{store.engineStatus?.tinyasrVersion ?? 10} · Recommended {store.engineStatus?.recommendedThreads ?? 4} threads
      </span>
    </div>
    <div class="flex flex-wrap gap-2">
      <Badge tone={store.engineStatus?.modelLoaded ? "accent" : "neutral"}>
        Model RAM: {store.engineStatus?.modelLoaded ? "Loaded" : "Unloaded (Lazy)"}
      </Badge>
      <Badge tone={store.engineStatus?.hasVad ? "accent" : "warn"}>
        Silero VAD: {store.engineStatus?.hasVad ? "Ready" : "Missing"}
      </Badge>
      <Badge tone={store.engineStatus?.hasLid ? "accent" : "neutral"}>
        TinyLID: {store.engineStatus?.hasLid ? "Ready" : "Not installed"}
      </Badge>
      <Badge tone={store.engineStatus?.hasPara ? "accent" : "neutral"}>
        TinyPar: {store.engineStatus?.hasPara ? "Enabled" : "Not installed"}
      </Badge>
      <Badge tone={(store.engineStatus?.installedPacks ?? 0) > 0 ? "accent" : "warn"}>
        Installed language packs: {store.engineStatus?.installedPacks ?? 0}
      </Badge>
    </div>
  </div>

  <!-- Recent transcriptions (only shown when History is enabled) -->
  {#if store.settings.historyEnabled && !store.settings.privacyMode}
    <div class="rounded-xl border border-border bg-surface p-4 space-y-2.5">
      <div class="flex items-center justify-between">
        <h2 class="text-xs font-semibold">Recent Transcriptions</h2>
        <button
          type="button"
          onclick={() => (store.activeTab = "history")}
          class="text-xs text-accent hover:underline cursor-pointer"
        >
          Open Studio
        </button>
      </div>
      {#if store.history.length === 0}
        <p class="text-xs text-fg-muted">No recorded transcriptions yet.</p>
      {:else}
        <div class="divide-y divide-border">
          {#each store.history.slice(0, 5) as item}
            <div class="flex items-center justify-between gap-3 py-2 text-xs">
              <div class="min-w-0">
                <p class="truncate text-fg">{item.processedText}</p>
                <p class="text-[11px] text-fg-muted">
                  {item.language} · {formatDuration(item.durationMs)} · {item.targetApp ?? "Local"}
                </p>
              </div>
              <Button
                size="sm"
                variant="ghost"
                aria-label={store.t("copyAria")}
                title={store.t("copyAria")}
                onclick={() => navigator.clipboard.writeText(item.processedText)}
              >
                <Copy size={12} />
              </Button>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</section>
