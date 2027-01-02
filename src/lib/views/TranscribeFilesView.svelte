<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { api } from "$lib/api/client";
  import { store } from "$lib/stores/app.svelte";
  import type { FileTranscriptionOutput } from "$lib/api/types";
  import FileAudio from "@lucide/svelte/icons/file-audio";
  import Upload from "@lucide/svelte/icons/upload";
  import X from "@lucide/svelte/icons/x";
  import Copy from "@lucide/svelte/icons/copy";

  interface QueueItem {
    id: string;
    path: string;
    name: string;
    status: "queued" | "running" | "done" | "error";
    progress: number;
    languageOverride: string;
    result?: FileTranscriptionOutput;
    error?: string;
  }

  let queue = $state<QueueItem[]>([]);

  $effect(() => {
    let unlisten: (() => void) | undefined;
    void api.onFileProgress((prog) => {
      queue = queue.map((q) =>
        q.id === prog.fileId ? { ...q, progress: Math.round(prog.progress * 100) } : q
      );
    }).then((fn) => (unlisten = fn));
    return () => unlisten?.();
  });

  async function pickAudioFiles() {
    const picked = await open({
      multiple: true,
      filters: [
        { name: "Audio Files", extensions: ["wav", "mp3", "flac", "ogg", "m4a", "aac"] },
      ],
    });
    if (!picked) return;
    const paths = Array.isArray(picked) ? picked : [picked];
    for (const p of paths) {
      queue = [
        ...queue,
        {
          id: crypto.randomUUID(),
          path: p,
          name: p.split(/[\\/]/).pop() ?? p,
          status: "queued",
          progress: 0,
          languageOverride: store.settings.manualLanguage ?? "",
        },
      ];
    }
    void runQueue();
  }

  async function runQueue() {
    for (const item of queue) {
      if (item.status !== "queued") continue;
      queue = queue.map((q) => (q.id === item.id ? { ...q, status: "running" } : q));
      try {
        const res = await api.transcribeAudioFile(
          item.id,
          item.path,
          item.languageOverride || undefined
        );
        queue = queue.map((q) =>
          q.id === item.id ? { ...q, status: "done", progress: 100, result: res } : q
        );
      } catch (err) {
        queue = queue.map((q) =>
          q.id === item.id ? { ...q, status: "error", error: String(err) } : q
        );
      }
    }
  }

  async function copyExport(item: QueueItem, fmt: "txt" | "srt" | "vtt" | "json") {
    if (!item.result) return;
    const text = item.result[fmt];
    await navigator.clipboard.writeText(text);
    store.notify(`Copied ${fmt.toUpperCase()} output`);
  }

  async function saveExportFile(item: QueueItem, fmt: "txt" | "srt" | "vtt" | "json") {
    if (!item.result) return;
    const base = item.name.replace(/\.[^.]+$/, "");
    const saved = await api.saveExportedTranscript(base, fmt, item.result[fmt]);
    if (saved) store.notify(`Saved ${base}.${fmt}`);
  }
</script>

<section class="space-y-4">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-lg font-semibold tracking-tight">{store.t("filesTitle")}</h1>
      <p class="text-xs text-fg-muted">
        Offline pure-Rust decoding (WAV, MP3, FLAC, OGG, M4A/AAC) · Full-context TinyASR beam search
      </p>
    </div>
    <Button variant="primary" onclick={pickAudioFiles}>
      <Upload size={14} />
      Select Audio Files
    </Button>
  </header>

  <div class="rounded-xl border border-dashed border-border bg-surface p-6 text-center text-xs text-fg-muted">
    <FileAudio size={24} class="mx-auto mb-2 text-accent" />
    <p>Choose one or more local audio files to run full-context transcription with timestamps.</p>
  </div>

  <div class="space-y-3">
    {#each queue as item}
      <div class="rounded-xl border border-border bg-surface p-4 space-y-2.5">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="flex items-center gap-2">
            <span class="text-xs font-medium">{item.name}</span>
            <Badge tone={item.status === "done" ? "accent" : item.status === "error" ? "danger" : "neutral"}>
              {item.status === "running" ? `Transcribing ${item.progress}%` : item.status}
            </Badge>
          </div>
          {#if item.status === "running"}
            <Button size="sm" variant="danger" onclick={() => void api.cancelFileTranscription(item.id)}>
              <X size={12} /> Cancel
            </Button>
          {/if}
        </div>

        {#if item.error}
          <p class="text-xs text-danger">{item.error}</p>
        {/if}

        {#if item.result}
          <div class="rounded-lg border border-border bg-bg p-3 text-xs leading-relaxed">
            {item.result.record.processedText}
          </div>
          <div class="flex flex-wrap items-center justify-between gap-2 text-[11px] text-fg-muted">
            <span>
              Lang: {item.result.record.language} · Inference: {item.result.record.latencyMs} ms ({item.result.record.realTimeFactor.toFixed(2)}× RT)
            </span>
            <div class="flex flex-wrap items-center gap-1.5">
              {#each ["txt", "srt", "vtt", "json"] as const as fmt}
                <Button size="sm" onclick={() => void copyExport(item, fmt)}>
                  <Copy size={11} /> {fmt.toUpperCase()}
                </Button>
                <Button size="sm" variant="ghost" onclick={() => void saveExportFile(item, fmt)}>
                  Save .{fmt}
                </Button>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    {/each}
  </div>
</section>
