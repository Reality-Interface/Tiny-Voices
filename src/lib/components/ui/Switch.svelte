<script lang="ts">
  import { Switch as BitsSwitch } from "bits-ui";
  import { cn } from "$lib/utils";

  interface Props {
    checked: boolean;
    onCheckedChange: (next: boolean) => void;
    label?: string;
    disabled?: boolean;
  }

  let {
    checked = $bindable(),
    onCheckedChange,
    label,
    disabled = false,
  }: Props = $props();
</script>

<BitsSwitch.Root
  {checked}
  {disabled}
  aria-label={label}
  onCheckedChange={(v) => {
    checked = v;
    onCheckedChange(v);
  }}
  class={cn(
    "inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border p-0.5 transition-colors duration-150 disabled:opacity-45",
    checked ? "bg-accent border-accent" : "bg-surface-2 border-border"
  )}
>
  <BitsSwitch.Thumb
    class={cn(
      "pointer-events-none block h-3.5 w-3.5 rounded-full shadow-xs transition-transform duration-150",
      checked ? "translate-x-4 bg-accent-fg" : "translate-x-0 bg-fg/75"
    )}
  />
</BitsSwitch.Root>
