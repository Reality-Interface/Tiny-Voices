<script lang="ts">
  import { store } from "$lib/stores/app.svelte";

  interface Props {
    rms: number;
    active: boolean;
    bars?: number;
    compact?: boolean;
    onDark?: boolean;
    ariaLabel?: string;
  }

  let {
    rms = 0,
    active = false,
    bars = 12,
    compact = false,
    onDark = false,
    ariaLabel,
  }: Props = $props();

  const multipliers = [0.45, 0.72, 0.95, 0.65, 1.0, 0.85, 0.92, 0.6, 0.98, 0.75, 0.55, 0.4];

  function barHeightPx(idx: number): number {
    const mult = multipliers[idx % multipliers.length];
    const scaled = active ? Math.min(1, Math.max(0.14, rms * 4.5 * mult)) : 0.14;
    return Math.round((compact ? 18 : 26) * scaled);
  }
</script>

<div
  class="flex items-center gap-0.5"
  role="meter"
  aria-label={ariaLabel ?? store.t("waveformAria")}
  aria-valuemin={0}
  aria-valuemax={1}
  aria-valuenow={Number(rms.toFixed(3))}
>
  {#each Array.from({ length: bars }, (_, idx) => idx) as idx}
    <span
      class="w-1 rounded-full transition-all duration-100 {onDark
        ? active
          ? 'bg-white'
          : 'bg-white/25'
        : active
          ? 'bg-accent'
          : 'bg-border'}"
      style="height: {barHeightPx(idx)}px"
    ></span>
  {/each}
</div>
