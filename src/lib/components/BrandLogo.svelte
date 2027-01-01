<script lang="ts">
  interface Props {
    size?: number;
    class?: string;
  }

  let { size = 24, class: className = "" }: Props = $props();
</script>

<!-- Uses the exact optical flow contour emblem geometry from logo/reality-interface-optical-flow-white.svg -->
<svg
  xmlns="http://www.w3.org/2000/svg"
  width={size}
  height={size}
  viewBox="0 0 512 512"
  role="img"
  aria-label="Tiny Voices emblem"
  class={className}
>
  <defs>
    <clipPath id="tv-disc"><circle cx="256" cy="256" r="224" /></clipPath>
    <clipPath id="tv-a"><path d="M303 -20 C390 145 114 367 201 532 L-30 532 V-20Z" /></clipPath>
    <clipPath id="tv-b"><path d="M311 -20 C398 145 122 367 209 532 L542 532 V-20Z" /></clipPath>
  </defs>
  <g clip-path="url(#tv-disc)">
    <g clip-path="url(#tv-a)">
      {#each [22,54,86,118,150,182,214,246,278,310,342,374,406,438,470,502,534,566] as r}
        <circle cx="324" cy="155" {r} fill="none" stroke="currentColor" stroke-width="18" />
      {/each}
    </g>
    <g clip-path="url(#tv-b)">
      {#each [22,54,86,118,150,182,214,246,278,310,342,374,406,438,470,502,534,566] as r}
        <circle cx="188" cy="357" {r} fill="none" stroke="currentColor" stroke-width="18" />
      {/each}
    </g>
  </g>
</svg>
