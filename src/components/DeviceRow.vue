<script setup lang="ts">
/**
 * One device in a list. The name always shows in full (it wraps instead of
 * being cut off), followed by its status and address, and its pairing state.
 * Opening the device and pairing are separate buttons, so neither is nested
 * inside the other.
 */
import { computed } from "vue";
import { ChevronRight, MonitorSmartphone, ShieldCheck } from "lucide-vue-next";
import type { Device } from "../composables/useDevices";
import { formatLastSeen } from "../utils/time";
import StatusChip from "./StatusChip.vue";

const props = defineProps<{
  device: Device;
  /** Seen recently or reachable right now. */
  online: boolean;
  /** Something is being dragged over this row. */
  dropTarget?: boolean;
  /** This row's device is the one shown elsewhere on screen. */
  selected?: boolean;
}>();

const emit = defineEmits<{
  (e: "select", id: string): void;
  (e: "pair", id: string): void;
}>();

const pairLabel = computed(() => (props.device.trust === "needs_repair" ? "Re-pair" : "Pair"));
</script>

<template>
  <div
    :data-device-id="device.id"
    class="flex items-center gap-3 rounded-2xl border p-3 pr-4 transition-colors"
    :class="[
      dropTarget
        ? 'border-primary bg-primary/10 ring-2 ring-primary'
        : selected
          ? 'border-primary bg-primary/8'
          : 'border-surface-container-highest bg-surface-container hover:border-outline-variant',
    ]"
  >
    <button
      type="button"
      class="flex min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-xl text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
      :aria-current="selected ? 'true' : undefined"
      @click="emit('select', device.id)"
    >
      <span
        class="relative flex h-11 w-11 shrink-0 items-center justify-center rounded-full border-2"
        :class="online && device.trust === 'paired' ? 'border-secondary text-secondary' : 'border-outline-variant text-on-surface-variant'"
      >
        <MonitorSmartphone class="h-5 w-5" aria-hidden="true" />
      </span>

      <span class="flex min-w-0 flex-1 flex-col gap-1">
        <span class="text-body-lg font-semibold text-on-surface [overflow-wrap:anywhere]">{{ device.name }}</span>
        <span class="flex flex-wrap items-center gap-x-2 gap-y-1 text-body-sm text-on-surface-variant">
          <span v-if="online" class="inline-flex items-center gap-1.5 text-success">
            <span class="h-1.5 w-1.5 rounded-full bg-success" aria-hidden="true"></span>Online
          </span>
          <span v-else>Last seen {{ formatLastSeen(device.last_seen) }}</span>
          <span class="font-code-display">{{ device.ip }}</span>
        </span>
        <span class="flex flex-wrap gap-1.5">
          <StatusChip v-if="device.trust === 'paired'" tone="secondary">
            <ShieldCheck class="h-3 w-3" aria-hidden="true" />Paired
          </StatusChip>
          <StatusChip v-else-if="device.trust === 'needs_repair'" tone="warning">Needs re-pairing</StatusChip>
          <StatusChip v-else tone="neutral">Not paired</StatusChip>
        </span>
      </span>

      <ChevronRight v-if="device.trust === 'paired'" class="h-5 w-5 shrink-0 text-outline" aria-hidden="true" />
    </button>

    <button
      v-if="device.trust !== 'paired'"
      type="button"
      class="h-10 shrink-0 cursor-pointer rounded-xl px-4 text-body-md font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
      :class="
        device.trust === 'needs_repair'
          ? 'border border-warning text-warning hover:bg-warning/10'
          : 'bg-primary text-on-primary hover:bg-primary-fixed-dim'
      "
      :aria-label="`${pairLabel} ${device.name}`"
      @click="emit('pair', device.id)"
    >
      {{ pairLabel }}
    </button>
  </div>
</template>
