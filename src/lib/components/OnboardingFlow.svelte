<script lang="ts">
  import BrandLogo from "./BrandLogo.svelte";
  import Button from "./ui/Button.svelte";
  import Badge from "./ui/Badge.svelte";
  import { store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import { formatShortcutFromEvent } from "$lib/utils";
  import Check from "@lucide/svelte/icons/check";
  import Download from "@lucide/svelte/icons/download";
  import Mic from "@lucide/svelte/icons/mic";
  import Shield from "@lucide/svelte/icons/shield";
  import Keyboard from "@lucide/svelte/icons/keyboard";
  import Sparkles from "@lucide/svelte/icons/sparkles";

  let step = $state(store.settings.onboardingStep || 0);
  let downloading = $state(false);
  let testResult = $state("");

  const steps = [
    "Privacy",
    "Microphone & OS",
    "Language Packs",
    "Shortcut",
    "Test Dictation",
  ];

  async function persistStep(next: number) {
    step = next;
    await store.saveSettings({ ...store.settings, onboardingStep: next });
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
    await store.saveSettings({
      ...store.settings,
      onboardingCompleted: true,
      onboardingStep: 4,
    });
  }
</script>

<div class="flex h-screen items-center justify-center bg-bg p-6">
  <div class="w-full max-w-2xl rounded-xl border border-border bg-surface p-6 shadow-sm">
    <div class="mb-6 flex items-center justify-between">
      <div class="flex items-center gap-3">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl border border-border bg-surface-2">
          <BrandLogo size={24} />
        </div>
        <div>
          <h1 class="text-base font-semibold">Tiny Voices Setup</h1>
          <p class="text-xs text-fg-muted">Your voice. Your device. Your privacy.</p>
        </div>
      </div>
      <Badge tone="accent">Step {step + 1} of 5</Badge>
    </div>

    <div class="mb-6 grid grid-cols-5 gap-1.5">
      {#each steps as label, idx}
        <button
          type="button"
          onclick={() => void persistStep(idx)}
          class="rounded-md border px-2 py-1.5 text-[11px] font-medium transition-colors cursor-pointer {idx === step
            ? 'border-accent bg-accent text-accent-fg'
            : idx < step
              ? 'border-border bg-surface-2 text-fg'
              : 'border-border bg-bg text-fg-muted'}"
        >
          {label}
        </button>
      {/each}
    </div>

    {#if step === 0}
      <div class="space-y-3 text-xs leading-relaxed text-fg-muted">
        <div class="flex items-center gap-2 text-sm font-medium text-fg">
          <Shield size={16} class="text-accent" />
          100% Offline Speech Dictation
        </div>
        <p>
          Tiny Voices transcribes speech locally on your CPU using quantized TinyASR models, Silero VAD,
          and TinyLID. No audio or transcripts ever leave your device, no accounts are required, and no
          background recording occurs while idle.
        </p>
      </div>
    {:else if step === 1}
      <div class="space-y-4 text-xs">
        <div class="flex items-center gap-2 text-sm font-medium">
          <Mic size={16} class="text-accent" />
          Microphone & System Permissions
        </div>
        <div class="grid grid-cols-2 gap-3">
          <div class="rounded-lg border border-border bg-bg p-3">
            <div class="text-fg-muted">Microphone Access</div>
            <div class="mt-1 font-medium capitalize">{store.permissions?.microphone ?? "checking…"}</div>
          </div>
          <div class="rounded-lg border border-border bg-bg p-3">
            <div class="text-fg-muted">System Text Insertion</div>
            <div class="mt-1 font-medium capitalize">{store.permissions?.accessibility ?? "checking…"}</div>
          </div>
        </div>
        <label class="block space-y-1.5">
          <span class="text-fg-muted">Preferred Microphone</span>
          <select
            class="w-full rounded-lg border border-border bg-bg px-3 py-2 text-xs"
            value={store.settings.selectedMicId ?? ""}
            onchange={(e) =>
              void store.saveSettings({
                ...store.settings,
                selectedMicId: e.currentTarget.value || null,
              })}
          >
            <option value="">System Default Microphone</option>
            {#each store.microphones as mic}
              <option value={mic.id}>{mic.name} ({mic.sampleRate} Hz)</option>
            {/each}
          </select>
        </label>
      </div>
    {:else if step === 2}
      <div class="space-y-3 text-xs">
        <div class="flex items-center justify-between">
          <span class="text-sm font-medium">Download Essential Language Packs</span>
          <Button variant="primary" size="sm" disabled={downloading} onclick={installEssentials}>
            <Download size={13} />
            {downloading ? "Downloading…" : "Install English + VAD + TinyLID (~38 MiB)"}
          </Button>
        </div>
        <p class="text-fg-muted">
          Downloads occur directly over HTTPS from TelegramMessenger/TinyASR with SHA-256 verification.
          You can also import packs offline in Language Packs.
        </p>
        <div class="flex flex-wrap gap-2">
          <Badge tone={store.engineStatus?.hasVad ? "accent" : "warn"}>
            Silero VAD: {store.engineStatus?.hasVad ? "Ready" : "Not installed"}
          </Badge>
          <Badge tone={store.engineStatus?.hasLid ? "accent" : "warn"}>
            TinyLID: {store.engineStatus?.hasLid ? "Ready" : "Optional / Not installed"}
          </Badge>
          <Badge tone={(store.engineStatus?.installedPacks ?? 0) > 0 ? "accent" : "warn"}>
            Speech Packs: {store.engineStatus?.installedPacks ?? 0}
          </Badge>
        </div>
      </div>
    {:else if step === 3}
      <div class="space-y-3 text-xs">
        <div class="flex items-center gap-2 text-sm font-medium">
          <Keyboard size={16} class="text-accent" />
          Global Dictation Shortcut
        </div>
        <div class="grid grid-cols-2 gap-3">
          <label class="space-y-1">
            <span class="text-fg-muted">Primary Hotkey</span>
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
            <span class="text-fg-muted">Activation Mode</span>
            <select
              class="w-full rounded-lg border border-border bg-bg px-3 py-2 text-xs"
              value={store.settings.activationMode}
              onchange={(e) =>
                void store.saveSettings({
                  ...store.settings,
                  activationMode: e.currentTarget.value as typeof store.settings.activationMode,
                })}
            >
              <option value="toggle">Toggle (Press to start/stop)</option>
              <option value="push_to_talk">Push-to-Talk (Hold to speak)</option>
              <option value="hands_free">Hands-Free (Auto-stop on silence)</option>
            </select>
          </label>
        </div>
      </div>
    {:else}
      <div class="space-y-3 text-xs">
        <div class="flex items-center gap-2 text-sm font-medium">
          <Sparkles size={16} class="text-accent" />
          Test Local Dictation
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
            {store.dictation.state === "idle" ? "Start Test Recording" : "Stop & Transcribe"}
          </Button>
          <span class="text-fg-muted">State: {store.dictation.state}</span>
        </div>
        <textarea
          rows={3}
          readonly
          value={testResult || store.dictation.processedText || store.dictation.partialText}
          placeholder="Your local offline transcript will appear here…"
          class="w-full rounded-lg border border-border bg-bg p-3 text-xs"
        ></textarea>
      </div>
    {/if}

    <div class="mt-6 flex items-center justify-between border-t border-border pt-4">
      <Button variant="ghost" onclick={finishOnboarding}>Skip for now</Button>
      <div class="flex items-center gap-2">
        {#if step > 0}
          <Button onclick={() => void persistStep(step - 1)}>Back</Button>
        {/if}
        {#if step < 4}
          <Button variant="primary" onclick={() => void persistStep(step + 1)}>Continue</Button>
        {:else}
          <Button variant="primary" onclick={finishOnboarding}>
            <Check size={14} />
            Finish Setup
          </Button>
        {/if}
      </div>
    </div>
  </div>
</div>
