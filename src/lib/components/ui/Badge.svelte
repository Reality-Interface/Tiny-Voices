<script lang="ts">
  import { cn } from "$lib/utils";
  import type { Snippet } from "svelte";

  interface Props {
    tone?: "neutral" | "accent" | "warn" | "danger";
    class?: string;
    children: Snippet;
  }

  let { tone = "neutral", class: className = "", children }: Props = $props();

  /* Pure monochrome grayscale contrast & border-style cues (accessible without chromatic color). */
  const tones = {
    neutral: "bg-surface-2 text-fg-muted border-border",
    accent: "bg-fg text-bg border-fg font-semibold",
    warn: "bg-surface text-fg border-fg/35 border-dotted",
    danger: "bg-surface-2 text-fg border-fg/60 border-dashed font-semibold",
  };
</script>

<span
  class={cn(
    "inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-[11px] font-medium leading-tight",
    tones[tone],
    className
  )}
>
  {@render children()}
</span>
