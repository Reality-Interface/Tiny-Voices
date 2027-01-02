<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import type { AppProfile, ProfileCategory } from "$lib/api/types";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import Compass from "@lucide/svelte/icons/compass";

  let name = $state("");
  let appIdentifier = $state("");
  let category = $state<ProfileCategory>("custom");
  let developerMode = $state(false);
  let excluded = $state(false);

  async function detectCurrent() {
    const fg = await api.getForegroundApp();
    appIdentifier = fg.appIdentifier || fg.appName;
    name = fg.appName || "Detected App";
    store.notify(`Detected ${fg.appName} (${fg.appIdentifier})`);
  }

  async function addProfile() {
    if (!name.trim() || !appIdentifier.trim()) return;
    const item: AppProfile = {
      id: 0,
      name: name.trim(),
      category,
      appIdentifier: appIdentifier.trim(),
      languageOverride: null,
      processingMode: developerMode ? "custom" : null,
      insertionBehavior: null,
      developerMode,
      excluded,
    };
    await api.upsertProfile(item);
    store.profiles = await api.listProfiles();
    name = "";
    appIdentifier = "";
  }
</script>

<section class="space-y-4">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-lg font-semibold tracking-tight">{store.t("profilesTitle")}</h1>
      <p class="text-xs text-fg-muted">
        Customize formatting, developer mode, insertion behavior, or privacy exclusions by process name / bundle ID
      </p>
    </div>
    <Button size="sm" onclick={detectCurrent}><Compass size={13} /> {store.t("inspectWindowBtn")}</Button>
  </header>

  <div class="rounded-xl border border-border bg-surface p-4 space-y-3 text-xs">
    <div class="grid grid-cols-1 gap-2.5 md:grid-cols-3">
      <input
        type="text"
        bind:value={name}
        placeholder="Profile name (e.g. VS Code)"
        class="rounded-lg border border-border bg-bg px-3 py-1.5"
      />
      <input
        type="text"
        bind:value={appIdentifier}
        placeholder="Process / Bundle ID (Code.exe / com.microsoft.VSCode)"
        class="rounded-lg border border-border bg-bg px-3 py-1.5 font-mono"
      />
      <select bind:value={category} class="rounded-lg border border-border bg-bg px-3 py-1.5">
        <option value="code_editor">Code Editor</option>
        <option value="email">Email</option>
        <option value="messaging">Messaging</option>
        <option value="browser">Browser</option>
        <option value="documents">Documents</option>
        <option value="custom">Custom</option>
      </select>
    </div>
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-4">
        <label class="flex items-center gap-2">
          <Switch bind:checked={developerMode} onCheckedChange={(v) => (developerMode = v)} />
          <span>Developer Mode (camelCase / snake_case / paths)</span>
        </label>
        <label class="flex items-center gap-2">
          <Switch bind:checked={excluded} onCheckedChange={(v) => (excluded = v)} />
          <span>Exclude App (Privacy Block)</span>
        </label>
      </div>
      <Button variant="primary" size="sm" onclick={addProfile}><Plus size={13} /> Save Profile</Button>
    </div>
  </div>

  <div class="rounded-xl border border-border bg-surface divide-y divide-border">
    {#if store.profiles.length === 0}
      <p class="p-4 text-xs text-fg-muted">No app profiles configured.</p>
    {:else}
      {#each store.profiles as prof}
        <div class="flex items-center justify-between gap-3 p-3 text-xs">
          <div>
            <div class="flex items-center gap-2">
              <span class="font-medium">{prof.name}</span>
              <code class="rounded bg-bg px-1.5 py-0.5 text-[11px]">{prof.appIdentifier}</code>
              <Badge>{prof.category}</Badge>
              {#if prof.developerMode}<Badge tone="accent">Developer</Badge>{/if}
              {#if prof.excluded}<Badge tone="danger">Excluded</Badge>{/if}
            </div>
          </div>
          <Button
            size="sm"
            variant="ghost"
            aria-label={store.t("deleteAria")}
            title={store.t("deleteAria")}
            onclick={async () => {
              await api.deleteProfile(prof.id);
              store.profiles = await api.listProfiles();
            }}
          >
            <Trash2 size={13} />
          </Button>
        </div>
      {/each}
    {/if}
  </div>
</section>
