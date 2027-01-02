<script lang="ts">
  import BrandLogo from "./BrandLogo.svelte";
  import BrandText from "./BrandText.svelte";
  import Button from "./ui/Button.svelte";
  import Badge from "./ui/Badge.svelte";
  import { APP_VERSION, resolveEffectiveTheme, store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import {
    detectSystemLocale,
    UI_LANGUAGES,
    type MessageKey,
  } from "$lib/i18n";
  import { formatShortcutFromEvent } from "$lib/utils";
  import Check from "@lucide/svelte/icons/check";
  import Download from "@lucide/svelte/icons/download";
  import Globe from "@lucide/svelte/icons/globe";
  import Keyboard from "@lucide/svelte/icons/keyboard";
  import Mic from "@lucide/svelte/icons/mic";
  import Moon from "@lucide/svelte/icons/moon";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Shield from "@lucide/svelte/icons/shield";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import Sun from "@lucide/svelte/icons/sun";

  let step = $state(store.settings.onboardingStep || 0);
  let hasUserNavigated = false;
  let downloading = $state(false);
  let testResult = $state("");

  $effect(() => {
    if (!hasUserNavigated) {
      step = store.settings.onboardingStep || 0;
    }
  });

  const stepKeys: MessageKey[] = [
    "stepPrivacy",
    "stepMicOs",
    "stepPacks",
    "stepShortcut",
    "stepTest",
  ];

  const systemLangOption = $derived.by(() => {
    const code = detectSystemLocale();
    const match = UI_LANGUAGES.find((l) => l.code === code);
    return store.t("systemLanguageOption", {
      lang: match ? match.nativeLabel : "English",
    });
  });

  const isLight = $derived(resolveEffectiveTheme(store.settings.theme) === "light");

  function localizedPermission(value?: string | null): string {
    if (!value) {
      return store.permissionError ? store.t("permUnavailable") : store.t("checkingLabel");
    }
    switch (value.toLowerCase()) {
      case "granted":
        return store.t("permGranted");
      case "denied":
        return store.t("permDenied");
      case "prompt":
        return store.t("permPrompt");
      case "not_required":
        return store.t("permNotRequired");
      default:
        return value.replaceAll("_", " ");
    }
  }

  async function persistStep(next: number) {
    hasUserNavigated = true;
    step = next;
    await store.saveSettings({ ...store.settings, onboardingStep: next });
    if (
      next === 1 &&
      !store.environmentLoading &&
      (!store.permissions || store.microphones.length === 0)
    ) {
      void store.refreshEnvironment();
    }
  }

  async function installEssentials() {
    downloading = true;
    try {
      const needed = ["silero_vad.onnx", "tinylid.bin", "en-ru-uk.tzf"];
      for (const id of needed) {
        const pack = store.packs.find((p) => p.id === id);
        if (pack && !pack.installed) {
          await api.downloadLanguagePack(pack.id);
        }
      }
      await store.refreshPacks();
      store.notify("Essential English + VAD + TinyLID packs installed.");
    } catch (err) {
      store.notify(String(err), "error");
    } finally {
      downloading = false;
    }
  }

  async function finishOnboarding() {
    hasUserNavigated = true;
    await store.saveSettings({
      ...store.settings,
      onboardingCompleted: true,
      onboardingStep: 4,
    });
  }
</script>

<div class="flex min-h-screen items-center justify-center bg-bg p-6">
  <div class="w-full max-w-3xl rounded-xl border border-border bg-surface p-7 shadow-sm">
    <div class="mb-6 flex items-center justify-between gap-3">
      <div class="flex items-center gap-3.5">
        <div class="flex h-12 w-13 shrink-0 items-center justify-center rounded-xl border border-border bg-surface-2 px-1.5 text-fg shadow-2xs">
          <BrandLogo size={36} ariaLabel={store.t("emblemAria")} />
        </div>
        <div>
          <div class="flex items-center gap-2">
            <h1 class="text-lg font-bold tracking-tight"><BrandText text={store.t("setupTitle")} /></h1>
            <span class="rounded border border-border bg-surface-2 px-1.5 py-0.5 font-mono text-xs text-fg-muted">
              v{APP_VERSION}
            </span>
          </div>
          <p class="text-sm text-fg-muted">{store.t("tagline")}</p>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          onclick={() => void store.cycleTheme()}
          aria-label={store.t("cycleThemeAria")}
          title={store.t("cycleThemeAria")}
          class="flex h-7 w-7 items-center justify-center rounded-md border border-border bg-bg text-fg-muted hover:bg-surface-2 hover:text-fg transition-colors cursor-pointer"
        >
          {#if isLight}
            <Moon size={13} />
          {:else}
            <Sun size={13} />
          {/if}
        </button>
        <Badge tone="accent">{store.t("stepBadge", { current: step + 1, total: 5 })}</Badge>
      </div>
    </div>

    <div class="mb-6 grid grid-cols-5 gap-1.5">
      {#each stepKeys as key, idx}
        <button
          type="button"
          onclick={() => void persistStep(idx)}
          class="rounded-md border px-2 py-2 text-xs font-medium transition-colors cursor-pointer {idx === step
            ? 'border-accent bg-accent text-accent-fg'
            : idx < step
              ? 'border-border bg-surface-2 text-fg'
              : 'border-border bg-bg text-fg-muted'}"
        >
          {store.t(key)}
        </button>
      {/each}
    </div>

    {#if step === 0}
      <div class="space-y-4 text-sm leading-relaxed text-fg-muted">
        <div class="flex items-center gap-2 text-base font-medium text-fg">
          <Shield size={17} class="text-accent" />
          {store.t("privacyHeadline")}
        </div>
        <p>{store.t("privacyBody")}</p>

        <div class="grid grid-cols-1 gap-3 pt-1 md:grid-cols-2">
          <label class="block space-y-1.5 text-fg">
            <span class="flex items-center gap-1.5 text-xs font-medium">
              <Globe size={14} class="text-accent" />
              {store.t("appLanguageLabel")}
            </span>
            <select
              aria-label={store.t("appLanguageLabel")}
              class="w-full rounded-lg border border-border bg-bg px-3 py-2 text-sm text-fg"
              value={store.settings.uiLocale}
              onchange={(e) =>
                void store.saveSettings({
                  ...store.settings,
                  uiLocale: e.currentTarget.value,
                })}
            >
              <option value="en">English (Default)</option>
              <option value="system">{systemLangOption}</option>
              {#each UI_LANGUAGES.filter((l) => l.code !== "en") as lang}
                <option value={lang.code}>{lang.nativeLabel} — {lang.englishLabel}</option>
              {/each}
            </select>
          </label>

          <div class="space-y-1.5 text-fg">
            <div class="text-xs font-medium">
              {store.t("uiScaleLabel", { pct: store.settings.uiScalePercent })}
            </div>
            <div class="grid grid-cols-4 gap-1.5">
              {#each [
                { pct: 100, key: "uiScaleCompact" as const },
                { pct: 115, key: "uiScaleComfortable" as const },
                { pct: 130, key: "uiScaleLarge" as const },
                { pct: 145, key: "uiScaleExtraLarge" as const },
              ] as preset}
                <button
                  type="button"
                  onclick={() =>
                    void store.saveSettings({
                      ...store.settings,
                      uiScalePercent: preset.pct,
                    })}
                  class="rounded-lg border px-2 py-2 text-xs font-medium transition-colors cursor-pointer {store.settings.uiScalePercent === preset.pct
                    ? 'border-accent bg-accent text-accent-fg'
                    : 'border-border bg-bg text-fg-muted hover:text-fg'}"
                >
                  {preset.pct}%
                </button>
              {/each}
            </div>
          </div>
        </div>
      </div>
    {:else if step === 1}
      <div class="space-y-4 text-sm">
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2 text-sm font-medium">
            <Mic size={16} class="text-accent" />
            {store.t("micPermissionsHeading")}
          </div>
          <Button
            size="sm"
            variant="ghost"
            aria-label={store.t("refreshAria")}
            title={store.t("refreshAria")}
            disabled={store.environmentLoading}
            onclick={() => void store.refreshEnvironment()}
          >
            <RefreshCw size={12} class={store.environmentLoading ? "animate-spin" : ""} />
            {store.environmentLoading ? store.t("checkingLabel") : store.t("refreshBtn")}
          </Button>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <div class="rounded-lg border border-border bg-bg p-3">
            <div class="text-fg-muted">{store.t("micAccessLabel")}</div>
            <div class="mt-1 font-medium">{localizedPermission(store.permissions?.microphone)}</div>
          </div>
          <div class="rounded-lg border border-border bg-bg p-3">
            <div class="text-fg-muted">{store.t("textInsertionLabel")}</div>
            <div class="mt-1 font-medium">{localizedPermission(store.permissions?.accessibility)}</div>
          </div>
        </div>
        {#if store.permissionError}
          <div class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2 text-fg-muted">
            <span>{store.t("permCheckFailed", { error: store.permissionError })}</span>
            <Button size="sm" onclick={() => void store.refreshEnvironment()}>{store.t("retryBtn")}</Button>
          </div>
        {/if}
        {#if store.permissions?.microphone === "denied"}
          <div class="rounded-lg border border-border bg-bg px-3 py-2 text-fg-muted">
            {store.permissions.platform === "macos"
              ? store.t("macMicDeniedHint")
              : store.t("winMicDeniedHint")}
          </div>
        {/if}
        {#if store.permissions?.accessibility === "denied"}
          <div class="rounded-lg border border-border bg-bg px-3 py-2 text-fg-muted">
            {store.t("macAxDeniedHint")}
          </div>
        {/if}
        <label class="block space-y-1.5">
          <span class="text-fg-muted">{store.t("preferredMicLabel")}</span>
          <select
            aria-label={store.t("preferredMicLabel")}
            class="w-full rounded-lg border border-border bg-bg px-3 py-2 text-xs"
            value={store.settings.selectedMicId ?? ""}
            onchange={(e) =>
              void store.saveSettings({
                ...store.settings,
                selectedMicId: e.currentTarget.value || null,
              })}
          >
            <option value="">{store.t("systemDefaultMic")}</option>
            {#each store.microphones as mic}
              <option value={mic.id}>{mic.name} ({mic.sampleRate} Hz)</option>
            {/each}
          </select>
        </label>
        {#if store.microphoneError}
          <p class="text-[11px] text-fg-muted">
            {store.t("micScanErrorHint", { error: store.microphoneError })}
          </p>
        {/if}
      </div>
    {:else if step === 2}
      <div class="space-y-3 text-xs">
        <div class="flex items-center justify-between gap-2">
          <span class="text-sm font-medium">{store.t("essentialPacksHeading")}</span>
          <Button variant="primary" size="sm" disabled={downloading} onclick={installEssentials}>
            <Download size={13} />
            {downloading ? store.t("downloadingLabel") : store.t("installEssentialsBtn")}
          </Button>
        </div>
        <p class="text-fg-muted">{store.t("packsDownloadDesc")}</p>
        <div class="flex flex-wrap gap-2">
          <Badge tone={store.engineStatus?.hasVad ? "accent" : "warn"}>
            {store.t("vadLabel")}: {store.engineStatus?.hasVad ? store.t("readyLabel") : store.t("missingLabel")}
          </Badge>
          <Badge tone={store.engineStatus?.hasLid ? "accent" : "warn"}>
            {store.t("lidLabel")}: {store.engineStatus?.hasLid ? store.t("readyLabel") : store.t("optionalMissingLabel")}
          </Badge>
          <Badge tone={(store.engineStatus?.installedPacks ?? 0) > 0 ? "accent" : "warn"}>
            {store.t("speechPacksLabel")}: {store.engineStatus?.installedPacks ?? 0}
          </Badge>
        </div>
      </div>
    {:else if step === 3}
      <div class="space-y-3 text-xs">
        <div class="flex items-center gap-2 text-sm font-medium">
          <Keyboard size={16} class="text-accent" />
          {store.t("globalShortcutHeading")}
        </div>
        <div class="grid grid-cols-2 gap-3">
          <label class="space-y-1">
            <span class="text-fg-muted">{store.t("primaryHotkeyLabel")}</span>
            <input
              type="text"
              class="w-full rounded-lg border border-border bg-bg px-3 py-2 font-mono text-xs"
              value={store.settings.shortcutDictate}
              onkeydown={(e) => {
                if (e.key === "Tab" || e.key === "Escape") return;
                const combo = formatShortcutFromEvent(e);
                if (combo) {
                  e.preventDefault();
                  void store.saveSettings({ ...store.settings, shortcutDictate: combo });
                }
              }}
              onchange={(e) =>
                void store.saveSettings({
                  ...store.settings,
                  shortcutDictate: e.currentTarget.value,
                })}
            />
          </label>
          <label class="space-y-1">
            <span class="text-fg-muted">{store.t("activationModeLabel")}</span>
            <select
              class="w-full rounded-lg border border-border bg-bg px-3 py-2 text-xs"
              value={store.settings.activationMode}
              onchange={(e) =>
                void store.saveSettings({
                  ...store.settings,
                  activationMode: e.currentTarget.value as typeof store.settings.activationMode,
                })}
            >
              <option value="toggle">{store.t("modeToggleDesc")}</option>
              <option value="push_to_talk">{store.t("modePushDesc")}</option>
              <option value="hands_free">{store.t("modeHandsFreeDesc")}</option>
            </select>
          </label>
        </div>
        <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2.5">
          <div>
            <div class="font-medium">{store.t("autostartTitle")}</div>
            <div class="text-[11px] text-fg-muted">{store.t("autostartDesc")}</div>
          </div>
          <input
            type="checkbox"
            class="h-4 w-4 accent-accent"
            checked={store.settings.startAtLogin}
            onchange={(e) =>
              void store.saveSettings({
                ...store.settings,
                startAtLogin: e.currentTarget.checked,
              })}
          />
        </label>
      </div>
    {:else}
      <div class="space-y-3 text-xs">
        <div class="flex items-center gap-2 text-sm font-medium">
          <Sparkles size={16} class="text-accent" />
          {store.t("testDictationHeading")}
        </div>
        <div class="flex items-center gap-2">
          <Button
            variant="primary"
            onclick={async () => {
              try {
                if (store.dictation.state === "idle") {
                  await api.startDictation();
                } else {
                  const snap = await api.stopDictation();
                  testResult = snap.processedText || snap.committedText;
                }
              } catch (err) {
                store.notify(String(err), "error");
              }
            }}
          >
            {store.dictation.state === "idle" ? store.t("startTestBtn") : store.t("stopTestBtn")}
          </Button>
          <span class="text-fg-muted">{store.t("statePrefix", { state: store.dictation.state })}</span>
        </div>
        <textarea
          rows={3}
          readonly
          value={testResult || store.dictation.processedText || store.dictation.partialText}
          placeholder={store.t("testPlaceholder")}
          class="w-full rounded-lg border border-border bg-bg p-3 text-xs"
        ></textarea>
      </div>
    {/if}

    <div class="mt-6 flex items-center justify-between border-t border-border pt-4">
      <Button variant="ghost" onclick={finishOnboarding}>{store.t("skipForNow")}</Button>
      <div class="flex items-center gap-2">
        {#if step > 0}
          <Button onclick={() => void persistStep(step - 1)}>{store.t("backBtn")}</Button>
        {/if}
        {#if step < 4}
          <Button variant="primary" onclick={() => void persistStep(step + 1)}>{store.t("continueBtn")}</Button>
        {:else}
          <Button variant="primary" onclick={finishOnboarding}>
            <Check size={14} />
            {store.t("finishSetupBtn")}
          </Button>
        {/if}
      </div>
    </div>
  </div>
</div>
