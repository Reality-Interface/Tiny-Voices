<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import { APP_VERSION, store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import BrandText from "$lib/components/BrandText.svelte";
  import { detectSystemLocale, UI_LANGUAGES } from "$lib/i18n";
  import { formatBytes } from "$lib/utils";
  import type { BenchmarkReport, PrivacyStorageInfo } from "$lib/api/types";
  import Activity from "@lucide/svelte/icons/activity";
  import Copy from "@lucide/svelte/icons/copy";
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Eye from "@lucide/svelte/icons/eye";
  import EyeOff from "@lucide/svelte/icons/eye-off";
  import Heart from "@lucide/svelte/icons/heart";
  import Info from "@lucide/svelte/icons/info";
  import KeyRound from "@lucide/svelte/icons/key-round";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Shield from "@lucide/svelte/icons/shield";
  import Trash2 from "@lucide/svelte/icons/trash-2";

  let privacyInfo = $state<PrivacyStorageInfo | null>(null);
  let benchResult = $state<BenchmarkReport | null>(null);
  let runningBench = $state(false);
  let showApiToken = $state(false);

  const systemLocaleLabel = $derived.by(() => {
    const detected = detectSystemLocale();
    const match = UI_LANGUAGES.find((l) => l.code === detected);
    return store.t("systemLanguageOption", {
      lang: match ? match.nativeLabel : "English",
    });
  });

  $effect(() => {
    void api.getPrivacyStorageInfo().then((v) => (privacyInfo = v));
  });

  async function patch(partial: Partial<typeof store.settings>) {
    await store.saveSettings({ ...store.settings, ...partial });
  }

  async function toggleAutostart(next: boolean) {
    await patch({ startAtLogin: next });
  }

  async function runBench() {
    runningBench = true;
    try {
      benchResult = await api.runDiagnosticBenchmark();
    } catch (err) {
      store.notify(String(err), "error");
    } finally {
      runningBench = false;
    }
  }

  async function wipeAll() {
    const fresh = await api.deleteAllUserData();
    store.settings = fresh;
    store.history = [];
    store.dictionary = [];
    store.snippets = [];
    store.profiles = [];
    privacyInfo = await api.getPrivacyStorageInfo();
    store.notify("Deleted all local user data");
  }
</script>

<section class="space-y-5 text-sm">
  <header class="flex flex-wrap items-center justify-between gap-2">
    <div>
      <h1 class="text-xl font-semibold tracking-tight">{store.t("settingsTitle")}</h1>
      <p class="text-sm text-fg-muted">{store.t("settingsSubtitle")}</p>
    </div>
    <span
      aria-label={`${store.t("appName")} v${APP_VERSION}`}
      class="inline-flex items-center gap-1.5 rounded border border-border bg-surface px-2.5 py-1 text-xs text-fg-muted"
    >
      <span class="font-brand text-fg">{store.t("appName")}</span>
      <span class="font-mono">v{APP_VERSION}</span>
    </span>
  </header>

  <!-- Dictation & Insertion -->
  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <h2 class="text-xs font-semibold">{store.t("dictationSection")}</h2>
    <div class="grid grid-cols-1 gap-3 md:grid-cols-3">
      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("activationModeLabel")}</span>
        <select
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.activationMode}
          onchange={(e) => void patch({ activationMode: e.currentTarget.value as typeof store.settings.activationMode })}
        >
          <option value="toggle">Toggle</option>
          <option value="push_to_talk">Push-to-Talk</option>
          <option value="hands_free">Hands-Free</option>
        </select>
      </label>

      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("recognitionQualityLabel")}</span>
        <select
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.recognitionMode}
          onchange={(e) => void patch({ recognitionMode: e.currentTarget.value as typeof store.settings.recognitionMode })}
        >
          <option value="accurate">Accurate (Beam 4 + Second Pass)</option>
          <option value="fast">Fast (Greedy / Low CPU)</option>
        </select>
      </label>

      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("textModeLabel")}</span>
        <select
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.processingMode}
          onchange={(e) => void patch({ processingMode: e.currentTarget.value as typeof store.settings.processingMode })}
        >
          <option value="raw">Raw (Speech engine only)</option>
          <option value="clean">Clean (Safe formatting)</option>
          <option value="custom">Custom (Dictionary + Dev rules)</option>
        </select>
      </label>
    </div>

    <div class="grid grid-cols-1 gap-3 md:grid-cols-2 pt-2">
      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("insertionModeLabel")}</span>
        <select
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.insertionBehavior}
          onchange={(e) => void patch({ insertionBehavior: e.currentTarget.value as typeof store.settings.insertionBehavior })}
        >
          <option value="auto_insert">Auto-Insert at Stop</option>
          <option value="live_insert">Live Chunk Insertion</option>
          <option value="review_before_insert">Review Before Inserting</option>
          <option value="copy_only">Copy Only (Clipboard)</option>
        </select>
      </label>

      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("commandPrefixLabel")}</span>
        <input
          type="text"
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.commandPrefix}
          onchange={(e) => void patch({ commandPrefix: e.currentTarget.value })}
        />
      </label>
    </div>

    <div class="grid grid-cols-1 gap-2.5 md:grid-cols-2 pt-2">
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("tinyparToggleLabel")}</span>
        <Switch checked={store.settings.useTinypar} onCheckedChange={(v) => void patch({ useTinypar: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("fillersToggleLabel")}</span>
        <Switch checked={store.settings.removeFillers} onCheckedChange={(v) => void patch({ removeFillers: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("devModeToggleLabel")}</span>
        <Switch checked={store.settings.developerMode} onCheckedChange={(v) => void patch({ developerMode: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("preserveClipboardLabel")}</span>
        <Switch checked={store.settings.preserveClipboard} onCheckedChange={(v) => void patch({ preserveClipboard: v })} />
      </label>
    </div>
  </div>

  <!-- Performance Controls & Diagnostics -->
  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <div class="flex items-center justify-between">
      <h2 class="text-xs font-semibold flex items-center gap-1.5"><Activity size={14} class="text-accent" /> {store.t("perfSection")}</h2>
      <Button size="sm" disabled={runningBench} onclick={runBench}>
        {runningBench ? store.t("benchmarkingBtn") : store.t("runBenchmarkBtn")}
      </Button>
    </div>

    <div class="grid grid-cols-1 gap-2.5 md:grid-cols-3">
      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("cpuThreadsLabel")}</span>
        <input
          type="number"
          min={0}
          max={32}
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.cpuThreads}
          onchange={(e) => void patch({ cpuThreads: Number(e.currentTarget.value) || 0 })}
        />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("lowMemoryLabel")}</span>
        <Switch checked={store.settings.lowMemoryMode} onCheckedChange={(v) => void patch({ lowMemoryMode: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("batterySaverLabel")}</span>
        <Switch checked={store.settings.batterySaverMode} onCheckedChange={(v) => void patch({ batterySaverMode: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("preloadModelLabel")}</span>
        <Switch checked={store.settings.preloadModels} onCheckedChange={(v) => void patch({ preloadModels: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("startAtLoginLabel")}</span>
        <Switch checked={store.settings.startAtLogin} onCheckedChange={(v) => void toggleAutostart(v)} />
      </label>
    </div>

    {#if benchResult}
      <div class="rounded-lg border border-border bg-bg p-3 text-[11px]">
        Model Load: <b>{benchResult.modelLoadMs} ms</b> · Inference: <b>{benchResult.inferenceMs} ms</b> ·
        RTF: <b>{benchResult.realTimeFactor.toFixed(3)}×</b> · Threads: <b>{benchResult.threads}</b>
      </div>
    {/if}
  </div>

  <!-- Privacy Dashboard -->
  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <div class="flex items-center justify-between">
      <h2 class="text-xs font-semibold flex items-center gap-1.5"><Shield size={14} class="text-accent" /> {store.t("privacySection")}</h2>
      <Button size="sm" variant="danger" onclick={wipeAll}><Trash2 size={12} /> {store.t("deleteAllDataBtn")}</Button>
    </div>

    <div class="grid grid-cols-1 gap-2.5 md:grid-cols-3">
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("privacyModeLabel")}</span>
        <Switch checked={store.settings.privacyMode} onCheckedChange={(v) => void patch({ privacyMode: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("strictOfflineLabel")}</span>
        <Switch checked={store.settings.strictOfflineMode} onCheckedChange={(v) => void patch({ strictOfflineMode: v })} />
      </label>
      <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
        <span>{store.t("optInHistoryLabel")}</span>
        <Switch checked={store.settings.historyEnabled} onCheckedChange={(v) => void patch({ historyEnabled: v })} />
      </label>
    </div>

    {#if privacyInfo}
      <p class="text-[11px] text-fg-muted">
        SQLite DB: {formatBytes(privacyInfo.databaseBytes)} ({privacyInfo.historyCount} transcripts, {privacyInfo.dictionaryCount} terms) ·
        Model storage: {formatBytes(privacyInfo.modelsBytes)}
      </p>
    {/if}
  </div>

  <!-- Local Loopback API -->
  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <div class="flex items-center justify-between gap-2">
      <h2 class="text-xs font-semibold flex items-center gap-1.5">
        <KeyRound size={14} class="text-accent" />
        {store.t("localApiSection")}
      </h2>
      <Switch
        checked={store.settings.localApiEnabled}
        label={store.t("localApiEnableLabel")}
        onCheckedChange={(v) => void patch({ localApiEnabled: v })}
      />
    </div>
    <p class="text-[11px] text-fg-muted">{store.t("localApiDesc")}</p>
    <div class="grid grid-cols-1 gap-3 md:grid-cols-3">
      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("localApiPortLabel")}</span>
        <input
          type="number"
          min={1024}
          max={65535}
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5 font-mono"
          value={store.settings.localApiPort}
          onchange={(e) => {
            const port = Math.min(65535, Math.max(1024, Number(e.currentTarget.value) || 48215));
            void patch({ localApiPort: port });
          }}
        />
      </label>
      <div class="md:col-span-2 space-y-1">
        <span class="text-fg-muted">{store.t("localApiTokenLabel")}</span>
        <div class="flex flex-wrap items-center gap-1.5">
          <input
            type={showApiToken ? "text" : "password"}
            readonly
            aria-label={store.t("localApiTokenLabel")}
            value={store.settings.localApiToken || ""}
            placeholder="Generated on enable"
            class="min-w-0 flex-1 rounded-lg border border-border bg-bg px-2.5 py-1.5 font-mono text-[11px]"
          />
          <Button
            size="sm"
            aria-label={store.t("localApiShowAria")}
            title={store.t("localApiShowAria")}
            onclick={() => (showApiToken = !showApiToken)}
          >
            {#if showApiToken}<EyeOff size={12} />{:else}<Eye size={12} />{/if}
          </Button>
          <Button
            size="sm"
            disabled={!store.settings.localApiToken}
            onclick={() => {
              if (store.settings.localApiToken) {
                void navigator.clipboard.writeText(store.settings.localApiToken);
                store.notify(store.t("copiedBtn"));
              }
            }}
          >
            <Copy size={12} />
            {store.t("localApiCopyBtn")}
          </Button>
          <Button size="sm" onclick={() => void store.rotateApiToken()}>
            <RefreshCw size={12} />
            {store.t("localApiRotateBtn")}
          </Button>
        </div>
      </div>
    </div>
  </div>

  <!-- Accessibility & Appearance -->
  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <h2 class="text-xs font-semibold">{store.t("accessibilitySection")}</h2>
    <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("themeSwitchLabel")}</span>
        <select
          aria-label={store.t("themeSwitchLabel")}
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.theme}
          onchange={(e) => void patch({ theme: e.currentTarget.value as typeof store.settings.theme })}
        >
          <option value="system">{store.t("themeSystem")}</option>
          <option value="light">{store.t("themeLight")}</option>
          <option value="dark">{store.t("themeDark")}</option>
          <option value="high_contrast">{store.t("themeHighContrast")}</option>
        </select>
      </label>
      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("appLanguageSettingLabel")}</span>
        <select
          aria-label={store.t("appLanguageSettingLabel")}
          class="w-full rounded-lg border border-border bg-bg px-2.5 py-1.5"
          value={store.settings.uiLocale}
          onchange={(e) => void patch({ uiLocale: e.currentTarget.value })}
        >
          <option value="en">English (Default)</option>
          <option value="system">{systemLocaleLabel}</option>
          {#each UI_LANGUAGES.filter((l) => l.code !== "en") as lang}
            <option value={lang.code}>{lang.nativeLabel} — {lang.englishLabel}</option>
          {/each}
        </select>
      </label>
      <div class="space-y-2 md:col-span-2">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="text-fg-muted">{store.t("uiScaleLabel", { pct: store.settings.uiScalePercent })}</span>
          <div class="flex flex-wrap gap-1.5">
            {#each [
              { pct: 100, key: "uiScaleCompact" as const },
              { pct: 115, key: "uiScaleComfortable" as const },
              { pct: 130, key: "uiScaleLarge" as const },
              { pct: 145, key: "uiScaleExtraLarge" as const },
            ] as preset}
              <button
                type="button"
                onclick={() => void patch({ uiScalePercent: preset.pct })}
                class="rounded-md border px-2.5 py-1 text-xs font-medium transition-colors cursor-pointer {store.settings.uiScalePercent === preset.pct
                  ? 'border-accent bg-accent text-accent-fg'
                  : 'border-border bg-bg text-fg-muted hover:text-fg'}"
              >
                {store.t(preset.key)} ({preset.pct}%)
              </button>
            {/each}
          </div>
        </div>
        <input
          type="range"
          aria-label={store.t("uiScaleLabel", { pct: store.settings.uiScalePercent })}
          min={95}
          max={150}
          step={5}
          value={store.settings.uiScalePercent}
          oninput={(e) => void patch({ uiScalePercent: Number(e.currentTarget.value) })}
          class="w-full accent-accent"
        />
      </div>
    </div>
    <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
      <label class="space-y-1">
        <span class="text-fg-muted">{store.t("transcriptFontSizeLabel", { px: store.settings.transcriptFontSize })}</span>
        <input
          type="range"
          min={14}
          max={28}
          value={store.settings.transcriptFontSize}
          oninput={(e) => void patch({ transcriptFontSize: Number(e.currentTarget.value) })}
          class="w-full accent-accent"
        />
      </label>
      <div class="flex flex-col gap-2">
        <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
          <span>{store.t("reducedMotionLabel")}</span>
          <Switch checked={store.settings.reducedMotion} onCheckedChange={(v) => void patch({ reducedMotion: v })} />
        </label>
        <label class="flex items-center justify-between rounded-lg border border-border bg-bg px-3 py-2">
          <span>{store.t("audioCuesLabel")}</span>
          <Switch checked={store.settings.audioCuesEnabled} onCheckedChange={(v) => void patch({ audioCuesEnabled: v })} />
        </label>
      </div>
    </div>
    <div class="pt-1">
      <Button size="sm" onclick={() => void patch({ onboardingCompleted: false })}>
        {store.t("reopenOnboardingBtn")}
      </Button>
    </div>
  </div>

  <!-- About & Ownership -->
  <div class="rounded-xl border border-border bg-surface p-4 space-y-3">
    <div class="flex items-center justify-between gap-2">
      <h2 class="text-xs font-semibold flex items-center gap-1.5">
        <Info size={14} class="text-accent" />
        <BrandText text={store.t("aboutSection")} />
      </h2>
      <span class="font-mono text-[11px] text-fg-muted">v{APP_VERSION}</span>
    </div>

    <div class="grid grid-cols-1 gap-2.5 md:grid-cols-3">
      <div class="rounded-lg border border-border bg-bg px-3 py-2">
        <div class="text-[11px] text-fg-muted">{store.t("aboutCreatorLabel")}</div>
        <div class="mt-0.5 font-medium text-fg">Gowtham Sridhar</div>
      </div>
      <div class="rounded-lg border border-border bg-bg px-3 py-2">
        <div class="text-[11px] text-fg-muted">{store.t("aboutOrgLabel")}</div>
        <div class="mt-0.5 font-medium text-fg">Reality Interface Organization</div>
      </div>
      <div class="rounded-lg border border-border bg-bg px-3 py-2">
        <div class="text-[11px] text-fg-muted">{store.t("aboutWebsiteLabel")}</div>
        <a
          href="https://www.gowthamsridhar.com/"
          target="_blank"
          rel="noopener noreferrer"
          onclick={(e) => {
            e.preventDefault();
            void api.openVerifiedLink("website");
          }}
          class="mt-0.5 inline-flex items-center gap-1 font-medium text-fg underline decoration-border underline-offset-2 hover:decoration-fg"
        >
          https://www.gowthamsridhar.com/
          <ExternalLink size={11} />
        </a>
      </div>
    </div>

    <div class="rounded-lg border border-border bg-bg px-3 py-2 text-[11px] leading-relaxed text-fg-muted">
      <span class="font-medium text-fg">{store.t("aboutLicenseLabel")}:</span>
      {store.t("aboutNotice")}
    </div>

    <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border bg-bg px-3 py-2.5">
      <p class="min-w-0 flex-1 text-[11px] leading-relaxed text-fg-muted">
        {store.t("aboutSponsorText")}
      </p>
      <a
        href="https://github.com/sponsors/Reality-Interface"
        target="_blank"
        rel="noopener noreferrer"
        onclick={(e) => {
          e.preventDefault();
          void api.openVerifiedLink("sponsor");
        }}
        class="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-accent bg-accent px-3 py-1.5 text-[11px] font-medium text-accent-fg transition-opacity hover:opacity-90"
      >
        <Heart size={12} />
        {store.t("aboutSponsorBtn")}
      </a>
    </div>
  </div>
</section>
