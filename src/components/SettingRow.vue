<script setup lang="ts">
/**
 * One setting: its name and an explanation on the left, the control on the
 * right (or below, when `stacked` or when the row is too narrow).
 *
 * The control slot receives `id` and `describedby`: put them on the control so
 * the visible name labels it (clicking the name toggles a switch) and screen
 * readers read the explanation.
 */
import { useId } from "vue";

const props = defineProps<{
  label: string;
  description?: string;
  /** Put the control under the text, full width (text inputs). */
  stacked?: boolean;
  /**
   * The name only describes the row and doesn't label a form control, so it
   * must not activate it (a "Check now" button, for example).
   */
  textOnly?: boolean;
}>();

const id = useId();
const descriptionId = `${id}-description`;
</script>

<template>
  <div
    class="flex gap-x-4 gap-y-3"
    :class="props.stacked ? 'flex-col' : 'flex-wrap items-center justify-between'"
  >
    <div class="flex min-w-0 flex-col gap-1" :class="props.stacked ? '' : 'flex-[1_1_8rem]'">
      <span v-if="props.textOnly" class="text-body-md font-medium text-on-surface">{{ props.label }}</span>
      <label v-else :for="id" class="cursor-pointer text-body-md font-medium text-on-surface">{{ props.label }}</label>
      <p v-if="props.description" :id="descriptionId" class="text-body-sm text-on-surface-variant">
        {{ props.description }}
      </p>
      <slot name="detail" />
    </div>
    <slot :id="id" :describedby="props.description ? descriptionId : undefined" />
  </div>
</template>
