<script setup lang="ts">
/**
 * An on/off switch. Give it either an `id` that a visible <label for> points
 * at (SettingRow does this), or a `label` for screen readers when there is no
 * visible label.
 */
defineProps<{
  modelValue: boolean;
  id?: string;
  /** Accessible name, only needed when no visible label points at `id`. */
  label?: string;
  /** Id of the text that explains the setting. */
  describedby?: string;
  disabled?: boolean;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: boolean];
  change: [value: boolean];
}>();

const onChange = (event: Event) => {
  const checked = (event.target as HTMLInputElement).checked;
  emit("update:modelValue", checked);
  emit("change", checked);
};
</script>

<template>
  <span
    class="relative inline-flex h-8 w-[52px] shrink-0"
    :class="disabled ? 'cursor-not-allowed opacity-50' : 'cursor-pointer'"
  >
    <input
      :id="id"
      type="checkbox"
      role="switch"
      class="peer absolute inset-0 m-0 h-full w-full cursor-[inherit] opacity-0"
      :checked="modelValue"
      :disabled="disabled"
      :aria-label="label"
      :aria-describedby="describedby"
      @change="onChange"
    />
    <span
      aria-hidden="true"
      class="pointer-events-none flex h-8 w-[52px] items-center rounded-full border-2 border-outline bg-surface-container-highest transition-colors peer-checked:border-primary peer-checked:bg-primary peer-focus-visible:ring-2 peer-focus-visible:ring-primary/60 peer-focus-visible:ring-offset-2 peer-focus-visible:ring-offset-surface-container-high peer-checked:[&>span]:h-6 peer-checked:[&>span]:w-6 peer-checked:[&>span]:translate-x-[18px] peer-checked:[&>span]:bg-on-primary"
    >
      <span class="ml-1 h-4 w-4 rounded-full bg-outline transition-all"></span>
    </span>
  </span>
</template>
