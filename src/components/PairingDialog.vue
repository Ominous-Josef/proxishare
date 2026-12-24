<script setup lang="ts">
/** Another device asked to pair: type the code it shows. */
import { computed, ref, watch } from "vue";
import { KeyRound } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import AppDialog from "./AppDialog.vue";

const props = defineProps<{
  isOpen: boolean;
  deviceName: string;
  /** The code is being checked: block a second submit. */
  busy?: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "confirm", code: string): void;
}>();

const CODE_LENGTH = 6;
const code = ref("");
const complete = computed(() => code.value.length === CODE_LENGTH);

watch(
  () => props.isOpen,
  (open) => {
    if (open) code.value = "";
  },
);

// Digits only, whatever was typed or pasted ("482 913" works).
const onInput = (event: Event) => {
  const input = event.target as HTMLInputElement;
  code.value = input.value.replace(/\D/g, "").slice(0, CODE_LENGTH);
  input.value = code.value;
};

const submit = () => {
  if (complete.value && !props.busy) emit("confirm", code.value);
};
</script>

<template>
  <AppDialog
    :open="isOpen"
    :title="`${deviceName} wants to pair`"
    :description="`Type the ${CODE_LENGTH}-digit code shown on that device. If it matches, nobody is in between.`"
    :icon="KeyRound"
    close-on="escape"
    @close="emit('close')"
  >
    <form id="pairing-code-form" @submit.prevent="submit">
      <label for="pairing-code" class="sr-only">Pairing code</label>
      <input
        id="pairing-code"
        :value="code"
        type="text"
        inputmode="numeric"
        autocomplete="one-time-code"
        :maxlength="CODE_LENGTH + 1"
        placeholder="000000"
        autofocus
        :disabled="busy"
        class="w-full rounded-xl border-2 border-outline-variant bg-surface-container-lowest p-3 text-center font-code-display text-[32px] leading-10 font-semibold tracking-[0.3em] text-primary outline-none transition-colors placeholder:text-outline-variant focus:border-primary disabled:opacity-60"
        @input="onInput"
      />
    </form>

    <template #actions>
      <AppButton variant="outline" :disabled="busy" @click="emit('close')">Decline</AppButton>
      <AppButton type="submit" form="pairing-code-form" variant="primary" :disabled="!complete || busy">
        {{ busy ? "Checking…" : "Pair" }}
      </AppButton>
    </template>
  </AppDialog>
</template>
