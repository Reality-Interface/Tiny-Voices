<script lang="ts">
  import { cn } from "$lib/utils";
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  interface Props extends HTMLButtonAttributes {
    variant?: "primary" | "secondary" | "ghost" | "danger";
    size?: "sm" | "md";
    children: Snippet;
  }

  let {
    variant = "secondary",
    size = "md",
    class: className = "",
    children,
    ...rest
  }: Props = $props();

  const variants = {
    primary:
      "bg-accent text-accent-fg border-accent hover:opacity-88 font-medium shadow-2xs",
    secondary:
      "bg-surface text-fg border-border hover:bg-surface-2 font-medium",
    ghost:
      "bg-transparent text-fg-muted border-transparent hover:bg-surface-2 hover:text-fg",
    danger:
      "bg-surface text-fg border-fg/50 border-dashed hover:bg-fg hover:text-bg hover:border-solid font-medium",
  };

  const sizes = {
    sm: "h-7 px-2.5 text-xs rounded-md gap-1.5",
    md: "h-8.5 px-3.5 text-xs rounded-lg gap-2",
  };
</script>

<button
  class={cn(
    "inline-flex items-center justify-center border transition-all duration-150 disabled:opacity-45 disabled:pointer-events-none cursor-pointer",
    variants[variant],
    sizes[size],
    className
  )}
  {...rest}
>
  {@render children()}
</button>
