<script setup lang="ts">
/**
 * One device: who it is and whether it's trusted, a drop zone to send to it,
 * its running transfers and its history. Beside the device list on wide
 * windows (no back button there), a page of its own on narrow ones.
 */
import { computed } from "vue";
import { Activity, ChevronLeft, MonitorSmartphone } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import ActiveTransferRow from "./ActiveTransferRow.vue";
import FileTransfer from "./FileTransfer.vue";
import StatusChip from "./StatusChip.vue";
import TransfersView from "./TransfersView.vue";
import { useFileTransfer } from "../composables/useFileTransfer";
import { isDeviceOnline, type Device } from "../composables/useDevices";
import { formatLastSeen } from "../utils/time";

const props = defineProps<{ device: Device }>();

const emit = defineEmits<{
  (e: "back"): void;
  (e: "pair", id: string): void;
  (e: "forget", id: string): void;
}>();

const { transfers } = useFileTransfer();

const online = computed(() => isDeviceOnline(props.device));
const activeTransfers = computed(() =>
  transfers.value.filter((t) => t.deviceId === props.device.id && ["in_progress", "paused"].includes(t.status)),
);
</script>

<template>
  <!-- Sections keep their height: an overflow-hidden flex child may otherwise shrink to nothing. -->
  <div class="flex w-full min-w-0 flex-col gap-6 [&>*]:shrink-0">
    <header class="flex items-start gap-3">
      <AppButton variant="ghost" size="icon" class="-ml-2 mt-1.5 shrink-0 lg:hidden" aria-label="Back to devices" @click="emit('back')">
        <ChevronLeft class="h-6 w-6" aria-hidden="true" />
      </AppButton>
      <span class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full border border-white/10 bg-surface-container text-primary" aria-hidden="true">
        <MonitorSmartphone class="h-6 w-6" />
      </span>
      <div class="flex min-w-0 flex-1 flex-col gap-1.5">
        <h2 class="text-headline-sm font-headline-sm text-on-surface [overflow-wrap:anywhere]">{{ device.name }}</h2>
        <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-body-sm text-on-surface-variant">
          <span v-if="online" class="inline-flex items-center gap-1.5 text-success">
            <span class="h-1.5 w-1.5 rounded-full bg-success" aria-hidden="true"></span>Online
          </span>
          <span v-else>Last seen {{ formatLastSeen(device.last_seen) }}</span>
          <span class="font-code-display">{{ device.ip }}</span>
          <StatusChip v-if="device.isTrusted" tone="success">Key verified</StatusChip>
          <StatusChip v-else-if="device.trust === 'needs_repair'" tone="warning">Needs re-pairing</StatusChip>
          <StatusChip v-else>Not paired</StatusChip>
        </div>
      </div>
      <div class="flex shrink-0 flex-wrap items-center justify-end gap-2">
        <AppButton v-if="!device.isTrusted" size="sm" variant="primary" @click="emit('pair', device.id)">
          {{ device.trust === "needs_repair" ? "Re-pair" : "Pair" }}
        </AppButton>
        <AppButton v-if="device.trust !== 'none'" size="sm" variant="danger-ghost" @click="emit('forget', device.id)">
          Forget
        </AppButton>
      </div>
    </header>

    <FileTransfer :device-id="device.id" :target-name="device.name" :target-ip="device.ip" :target-port="device.port" />

    <section
      v-if="activeTransfers.length > 0"
      aria-labelledby="device-active-title"
      class="flex flex-col overflow-hidden rounded-2xl border border-white/5 bg-surface-container-low"
    >
      <h3 id="device-active-title" class="flex items-center gap-2 border-b border-white/5 bg-primary/5 px-4 py-3 text-body-md font-medium text-primary sm:px-5">
        <Activity class="h-4 w-4" aria-hidden="true" />
        Active transfers
      </h3>
      <div class="flex flex-col divide-y divide-white/5">
        <ActiveTransferRow v-for="t in activeTransfers" :key="t.id" :transfer="t" show-files />
      </div>
    </section>

    <TransfersView :device-id="device.id" :device-name="device.name" />
  </div>
</template>
