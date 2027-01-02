<script lang="ts">
  import Button from "$lib/components/ui/Button.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import Badge from "$lib/components/ui/Badge.svelte";
  import { store } from "$lib/stores/app.svelte";
  import { api } from "$lib/api/client";
  import type { VoiceSnippet } from "$lib/api/types";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";

  let trigger = $state("");
  let expansion = $state("");
  let requiresPrefix = $state(true);

  async function addSnippet() {
    if (!trigger.trim() || !expansion.trim()) return;
    const item: VoiceSnippet = {
      id: 0,
      trigger: trigger.trim(),
      expansion: expansion.trim(),
      requiresCommandPrefix: requiresPrefix,
      enabled: true,
      description: "",
    };
    await api.upsertSnippet(item);
    store.snippets = await api.listSnippets();
    trigger = "";
    expansion = "";
  }
</script>

<section class="space-y-4">
  <header>
    <h1 class="text-lg font-semibold tracking-tight">{store.t("snippetsTitle")}</h1>
    <p class="text-xs text-fg-muted">
      Safe text expansions with placeholders (<code>{"{{date}}"}</code>, <code>{"{{time}}"}</code>, <code>{"{{weekday}}"}</code>).
      Prefix triggers with <code>{store.settings.commandPrefix}</code> to prevent accidental expansion.
    </p>
  </header>

  <div class="rounded-xl border border-border bg-surface p-4 space-y-3 text-xs">
    <div class="grid grid-cols-1 gap-2.5 md:grid-cols-3">
      <input
        type="text"
        bind:value={trigger}
        placeholder="Trigger phrase (e.g. my signature)"
        class="rounded-lg border border-border bg-bg px-3 py-1.5"
      />
      <textarea
        rows={2}
        bind:value={expansion}
        placeholder={"Expanded text (supports {{date}}, {{time}}, {{datetime}})"}
        class="md:col-span-2 rounded-lg border border-border bg-bg px-3 py-1.5"
      ></textarea>
    </div>
    <div class="flex items-center justify-between">
      <label class="flex items-center gap-2">
        <Switch bind:checked={requiresPrefix} onCheckedChange={(v) => (requiresPrefix = v)} />
        <span>Require command prefix (“{store.settings.commandPrefix} …”)</span>
      </label>
      <Button variant="primary" size="sm" onclick={addSnippet}><Plus size={13} /> Save Snippet</Button>
    </div>
  </div>

  <div class="rounded-xl border border-border bg-surface divide-y divide-border">
    {#if store.snippets.length === 0}
      <p class="p-4 text-xs text-fg-muted">No custom voice snippets yet.</p>
    {:else}
      {#each store.snippets as s}
        <div class="flex items-center justify-between gap-3 p-3 text-xs">
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="font-medium">“{s.trigger}”</span>
              {#if s.requiresCommandPrefix}
                <Badge tone="accent">Prefixed</Badge>
              {/if}
            </div>
            <p class="mt-1 whitespace-pre-wrap text-fg-muted">{s.expansion}</p>
          </div>
          <div class="flex items-center gap-2">
            <Switch
              checked={s.enabled}
              onCheckedChange={async (v) => {
                await api.upsertSnippet({ ...s, enabled: v });
                store.snippets = await api.listSnippets();
              }}
            />
            <Button
              size="sm"
              variant="ghost"
              aria-label={store.t("deleteAria")}
              title={store.t("deleteAria")}
              onclick={async () => {
                await api.deleteSnippet(s.id);
                store.snippets = await api.listSnippets();
              }}
            >
              <Trash2 size={13} />
            </Button>
          </div>
        </div>
      {/each}
    {/if}
  </div>
</section>
