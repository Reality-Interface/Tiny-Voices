<script lang="ts">
  interface Props {
    size?: number;
    class?: string;
    ariaLabel?: string;
  }

  let { size = 24, class: className = "", ariaLabel = "Tiny Voices emblem" }: Props = $props();
</script>

<!-- Matches logo/transcription-pulse-rounded.svg using `currentColor` for Light, Dark, and High Contrast themes -->
<svg
  xmlns="http://www.w3.org/2000/svg"
  width={size}
  height={size}
  viewBox="48 112 416 288"
  preserveAspectRatio="xMidYMid meet"
  role="img"
  aria-label={ariaLabel}
  class={className}
>
  <g transform="translate(0 25)">
    <path
      d="M305.0000 171.0000 L305.0000 171.0000 A32.0000 32.0000 0 0 1 337.0000 139.0000 L419.0000 139.0000 A32.0000 32.0000 0 0 1 451.0000 171.0000 L451.0000 256.7157 A20.0000 20.0000 0 0 1 445.1421 270.8579 L398.6863 317.3137 A16.0000 16.0000 0 0 1 387.3726 322.0000 L357.4623 322.0000 A11.0000 11.0000 0 0 1 348.5325 304.5768 L364.4675 282.4232 A11.0000 11.0000 0 0 0 355.5377 265.0000 L328.0000 265.0000 A23.0000 23.0000 0 0 1 305.0000 242.0000 Z"
      fill="currentColor"
    />
    <g transform="translate(512 0) scale(-1 1)">
      <path
        d="M305.0000 171.0000 L305.0000 171.0000 A32.0000 32.0000 0 0 1 337.0000 139.0000 L419.0000 139.0000 A32.0000 32.0000 0 0 1 451.0000 171.0000 L451.0000 256.7157 A20.0000 20.0000 0 0 1 445.1421 270.8579 L398.6863 317.3137 A16.0000 16.0000 0 0 1 387.3726 322.0000 L357.4623 322.0000 A11.0000 11.0000 0 0 1 348.5325 304.5768 L364.4675 282.4232 A11.0000 11.0000 0 0 0 355.5377 265.0000 L328.0000 265.0000 A23.0000 23.0000 0 0 1 305.0000 242.0000 Z"
        fill="currentColor"
      />
    </g>
    <rect x="225" y="209" width="16" height="16" rx="8" fill="currentColor" />
    <rect x="246" y="195" width="20" height="24" rx="10" fill="currentColor" />
    <rect x="271" y="209" width="16" height="16" rx="8" fill="currentColor" />
  </g>
</svg>
