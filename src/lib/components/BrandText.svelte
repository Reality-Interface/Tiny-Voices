<script lang="ts">
  import { splitBrandParts } from "$lib/utils";

  let { text, class: brandClass = "" }: { text: string; class?: string } = $props();
  const parts = $derived(splitBrandParts(text));
</script>

{#each parts as part}
  {#if part.isBrand}
    <span class="font-brand {brandClass}">{part.text}</span>
  {:else}
    {part.text}
  {/if}
{/each}
