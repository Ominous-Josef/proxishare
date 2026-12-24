<script setup lang="ts">
/** A small labelled pill for a state: pairing, transfer status and so on. */
export type ChipTone = "success" | "warning" | "danger" | "primary" | "secondary" | "neutral";

const props = withDefaults(defineProps<{ tone?: ChipTone }>(), { tone: "neutral" });

const toneClasses: Record<ChipTone, string> = {
  success: "bg-success/12 text-success",
  warning: "bg-warning/14 text-warning",
  danger: "bg-danger/12 text-danger",
  primary: "bg-primary/14 text-primary",
  secondary: "bg-secondary/12 text-secondary",
  neutral: "bg-surface-container-highest text-on-surface-variant",
};
</script>

<template>
  <span
    class="inline-flex items-center gap-1 rounded-full px-2 py-px text-xs leading-4 font-medium whitespace-nowrap"
    :class="toneClasses[props.tone]"
  >
    <slot />
  </span>
</template>
