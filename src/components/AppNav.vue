<script setup lang="ts">
/**
 * The app's main navigation, from one list of destinations:
 * - "rail": a 72px icon column on the left (640px and wider)
 * - "bar": a labelled bottom bar (narrower than 640px)
 * App renders both; each hides itself at the other's widths.
 */
import { Clock, Settings, Share2 } from "lucide-vue-next";
import type { Component } from "vue";

export type NavView = "devices" | "transfers" | "settings";

defineProps<{
  variant: "rail" | "bar";
  /** The destination to highlight (a device's page counts as Share). */
  active: NavView;
}>();

const emit = defineEmits<{ (e: "navigate", view: NavView): void }>();

const ITEMS: { view: NavView; label: string; icon: Component }[] = [
  { view: "devices", label: "Share", icon: Share2 },
  { view: "transfers", label: "History", icon: Clock },
  { view: "settings", label: "Settings", icon: Settings },
];
</script>

<template>
  <nav
    v-if="variant === 'rail'"
    aria-label="Main"
    class="hidden w-[72px] shrink-0 flex-col sm:flex items-center gap-2 border-r border-surface-container-high bg-surface-container-low py-4"
  >
    <img src="/app-icon.png" alt="" class="mb-4 h-8 w-8 object-contain drop-shadow-md" />
    <button
      v-for="item in ITEMS"
      :key="item.view"
      type="button"
      :aria-label="item.label"
      :title="item.label"
      :aria-current="active === item.view ? 'page' : undefined"
      class="flex h-12 w-12 cursor-pointer items-center justify-center rounded-[14px] transition-colors focus-visible:outline-2 focus-visible:outline-primary"
      :class="active === item.view ? 'bg-primary/16 text-primary' : 'text-on-surface-variant hover:bg-surface-container-highest hover:text-on-surface'"
      @click="emit('navigate', item.view)"
    >
      <component :is="item.icon" class="h-6 w-6" :stroke-width="active === item.view ? 2 : 1.5" aria-hidden="true" />
    </button>
  </nav>

  <nav
    v-else
    aria-label="Main"
    class="grid shrink-0 grid-cols-3 border-t sm:hidden border-surface-container-high bg-surface-container-low pb-[env(safe-area-inset-bottom)]"
  >
    <button
      v-for="item in ITEMS"
      :key="item.view"
      type="button"
      :aria-current="active === item.view ? 'page' : undefined"
      class="flex h-20 cursor-pointer flex-col items-center justify-center gap-1 text-xs leading-4 focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-primary"
      :class="active === item.view ? 'font-semibold text-primary' : 'font-medium text-on-surface-variant'"
      @click="emit('navigate', item.view)"
    >
      <span
        class="flex h-[30px] w-14 items-center justify-center rounded-full transition-colors"
        :class="active === item.view ? 'bg-primary/16' : ''"
      >
        <component :is="item.icon" class="h-6 w-6" :stroke-width="active === item.view ? 2 : 1.5" aria-hidden="true" />
      </span>
      {{ item.label }}
    </button>
  </nav>
</template>
