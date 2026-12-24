<script setup lang="ts">
/**
 * A card of related settings with a small coloured heading. Direct children
 * are separated by dividers, so rows don't need their own.
 */
import type { Component } from "vue";

export type SectionTone = "primary" | "secondary" | "success" | "tertiary" | "neutral";

withDefaults(defineProps<{ title: string; icon?: Component; tone?: SectionTone }>(), {
  icon: undefined,
  tone: "primary",
});

const toneClasses: Record<SectionTone, string> = {
  primary: "text-primary",
  secondary: "text-secondary",
  success: "text-success",
  tertiary: "text-tertiary-fixed",
  neutral: "text-on-surface-variant",
};
</script>

<template>
  <section class="rounded-2xl border border-white/5 bg-surface-container-high p-5 shadow-lg sm:p-6">
    <h3
      class="mb-5 flex items-center gap-2 text-label-caps font-label-caps uppercase"
      :class="toneClasses[tone]"
    >
      <component :is="icon" v-if="icon" class="h-4 w-4" aria-hidden="true" />
      {{ title }}
    </h3>
    <div class="flex flex-col divide-y divide-white/5 [&>*:not(:first-child)]:pt-5 [&>*:not(:last-child)]:pb-5">
      <slot />
    </div>
  </section>
</template>
