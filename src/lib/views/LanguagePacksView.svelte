<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import { formatBytes } from "$lib/utils";
  import Check from "@lucide/svelte/icons/check";
  import Download from "@lucide/svelte/icons/download";
  import FolderUp from "@lucide/svelte/icons/folder-up";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Search from "@lucide/svelte/icons/search";
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import X from "@lucide/svelte/icons/x";

  let query = $state("");
  let activeDownloads = $state<Record<string, boolean>>({});
  let refreshing = $state(false);

  const filtered = $derived(
    store.packs.filter((p) => {
      const q = query.trim().toLowerCase();
      return (
        !q ||
        p.displayName.toLowerCase().includes(q) ||
        p.languages.some((l) => l.toLowerCase().includes(q))
      );
    })
  );

  async function downloadPack(id: string) {
    activeDownloads = { ...activeDownloads, [id]: true };
    try {
      await api.downloadLanguagePack(id);
      await store.refreshPacks();
      store.notify("Installed and verified SHA-256 pack");
    } catch (err) {
      store.notify(String(err), "error");
    } finally {
      const next = { ...activeDownloads };
      delete next[id];
      activeDownloads = next;
    }
  }

  async function importOffline() {
    const picked = await open({
      multiple: false,
      filters: [{ name: "TinyASR Model Packs", extensions: ["tzf", "gz", "onnx", "bin", "tpar"] }],
    });
    if (!picked || Array.isArray(picked)) return;
    try {
      await api.importOfflineModelPack(picked);
      await store.refreshPacks();
      store.notify("Imported verified offline model pack");
    } catch (err) {
      store.notify(String(err), "error");
    }
  }

  async function refreshCatalog() {
    refreshing = true;
    try {
      store.packs = await api.refreshModelCatalog();
      store.notify("Catalog refreshed over HTTPS");
    } catch (err) {
      store.notify(String(err), "error");
    } finally {
      refreshing = false;
    }
  }
</script>

<section class="space-y-4">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-lg font-semibold tracking-tight">{store.t("packsTitle")}</h1>
      <p class="text-xs text-fg-muted">
        Official TelegramMessenger/TinyASR v{store.engineStatus?.tinyasrVersion ?? 10} · SHA-256 verified · HTTPS or Offline Import
      </p>
    </div>
    <div class="flex items-center gap-2">
      <Button size="sm" onclick={importOffline}><FolderUp size={13} /> {store.t("importOfflinePackBtn")}</Button>
      <Button
        size="sm"
        aria-label={store.t("refreshCatalogBtn")}
        title={store.t("refreshCatalogBtn")}
        disabled={refreshing || store.settings.strictOfflineMode || store.settings.privacyMode}
        onclick={refreshCatalog}
      >
        <RefreshCw size={13} /> {store.t("refreshCatalogBtn")}
      </Button>
    </div>
  </header>

  <div class="flex items-center gap-2 rounded-lg border border-border bg-surface px-3 py-1.5">
    <Search size={13} class="text-fg-muted" />
    <input
      type="text"
      bind:value={query}
      placeholder={store.t("packsSearchPlaceholder")}
      class="w-full bg-transparent text-xs outline-none"
    />
  </div>

  <div class="rounded-xl border border-border bg-surface divide-y divide-border">
    {#each filtered as pack}
      <div class="flex flex-wrap items-center justify-between gap-3 p-3.5 text-xs">
        <div class="min-w-0 space-y-1">
          <div class="flex flex-wrap items-center gap-2">
            <span class="font-medium">{pack.displayName}</span>
            {#if pack.isHelper}<Badge tone="accent">Core helper</Badge>{/if}
            {#if pack.installed}<Badge tone="accent"><Check size={10} /> Installed</Badge>{/if}
            {#if pack.updateAvailable}<Badge tone="warn">Update available</Badge>{/if}
          </div>
          <div class="text-[11px] text-fg-muted">
            Codes: {pack.languages.join(", ")} · Download: {formatBytes(pack.compressedBytes)}
            {#if pack.installed} · On disk: {formatBytes(pack.unpackedBytes)}{/if}
            · v{pack.version}
          </div>
          {#if activeDownloads[pack.id] && store.downloadProgress[pack.fileName]}
            <div class="text-[11px] text-accent">
              {store.downloadProgress[pack.fileName].phase}: {formatBytes(store.downloadProgress[pack.fileName].bytesDownloaded)}
              {#if store.downloadProgress[pack.fileName].totalBytes} / {formatBytes(store.downloadProgress[pack.fileName].totalBytes!)}{/if}
            </div>
          {/if}
        </div>

        <div class="flex items-center gap-1.5">
          {#if activeDownloads[pack.id]}
            <Button size="sm" variant="danger" onclick={() => void api.cancelModelDownload(pack.id)}>
              <X size={12} /> Cancel
            </Button>
          {:else if pack.installed}
            <Button
              size="sm"
              onclick={async () => {
                const ok = await api.verifyLanguagePack(pack.id);
                store.notify(ok ? `${pack.id} SHA-256 verified` : `${pack.id} verification failed`, ok ? "info" : "error");
              }}
            >
              <ShieldCheck size={12} /> Verify
            </Button>
            {#if pack.updateAvailable}
              <Button size="sm" variant="primary" onclick={() => void downloadPack(pack.id)}>Update</Button>
            {/if}
            <Button
              size="sm"
              variant="ghost"
              aria-label={store.t("deleteAria")}
              title={store.t("deleteAria")}
              onclick={async () => {
                await api.removeLanguagePack(pack.id);
                await store.refreshPacks();
              }}
            >
              <Trash2 size={12} />
            </Button>
          {:else}
            <Button
              size="sm"
              variant="primary"
              disabled={store.settings.strictOfflineMode || store.settings.privacyMode}
              onclick={() => void downloadPack(pack.id)}
            >
              <Download size={12} /> {store.t("downloadBtn")}
            </Button>
          {/if}
        </div>
      </div>
    {/each}
  </div>
</section>
