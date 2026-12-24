<script setup lang="ts">
/**
 * The title block every page starts with: the same size and spacing on
 * Share, History and Settings. Actions sit to the right and wrap below the
 * title when there isn't room.
 */
defineProps<{ title: string; description?: string }>();
</script>

<template>
  <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
    <div class="min-w-0 max-w-2xl">
      <h1 class="text-headline-xl font-headline-xl text-on-surface">{{ title }}</h1>
      <p v-if="description || $slots.description" class="mt-1 text-body-md text-on-surface-variant [overflow-wrap:anywhere]">
        <slot name="description">{{ description }}</slot>
      </p>
    </div>
    <div v-if="$slots.actions" class="flex flex-wrap items-center gap-3">
      <slot name="actions" />
    </div>
  </header>
</template>
