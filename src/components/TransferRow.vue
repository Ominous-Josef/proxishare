<script setup lang="ts">
/**
 * One past transfer: the name gets the full width (up to two lines); the
 * outcome, details (direction, device, size) and time sit below it and wrap. Folders can be
 * expanded to show their files.
 */
import { computed } from "vue";
import { ChevronDown, ChevronRight, Download, File, Folder, Upload } from "lucide-vue-next";
import type { TransferRecord } from "../composables/useFileTransfer";
import { formatBytes } from "../utils/format";
import { formatTransferDate } from "../utils/time";
import StatusChip, { type ChipTone } from "./StatusChip.vue";

const props = defineProps<{
  record: TransferRecord;
  /** Name the other device (the all-devices history); off on a device's own page. */
  showDevice?: boolean;
  expandable?: boolean;
  expanded?: boolean;
}>();

const emit = defineEmits<{ (e: "toggle", id: string): void }>();

const STATUSES: Record<string, { label: string; tone: ChipTone }> = {
  completed: { label: "Done", tone: "success" },
  partial_success: { label: "Partial", tone: "warning" },
  failed: { label: "Failed", tone: "danger" },
  cancelled: { label: "Cancelled", tone: "neutral" },
  in_progress: { label: "In progress", tone: "primary" },
  paused: { label: "Paused", tone: "neutral" },
  pending: { label: "Waiting", tone: "neutral" },
};

const status = computed(() => STATUSES[props.record.status] ?? { label: props.record.status, tone: "neutral" as ChipTone });
const sent = computed(() => props.record.direction === "send");

const detail = computed(() => {
  const r = props.record;
  const parts: string[] = [];
  const peer = r.device_name || "a device";
  if (props.showDevice) parts.push(sent.value ? `To ${peer}` : `From ${peer}`);
  else parts.push(sent.value ? "Sent" : "Received");
  if (r.is_dir) parts.push("Folder");
  // Unfinished transfers say how far they got.
  parts.push(
    r.status === "completed" || r.bytes_transferred >= r.total_size
      ? formatBytes(r.total_size)
      : `${formatBytes(r.bytes_transferred)} of ${formatBytes(r.total_size)}`,
  );
  return parts.join(" · ");
});
</script>

<template>
  <div class="flex items-center gap-3 px-4 py-3 sm:px-6">
    <span
      class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl"
      :class="sent ? 'bg-primary/12 text-primary' : 'bg-secondary/12 text-secondary'"
      :aria-label="sent ? 'Sent' : 'Received'"
      role="img"
    >
      <Upload v-if="sent" class="h-5 w-5" aria-hidden="true" />
      <Download v-else class="h-5 w-5" aria-hidden="true" />
    </span>

    <span class="flex min-w-0 flex-1 flex-col gap-1">
      <span class="flex min-w-0 items-start gap-1.5">
        <Folder v-if="record.is_dir" class="mt-0.5 h-4 w-4 shrink-0 text-on-surface-variant" aria-hidden="true" />
        <File v-else class="mt-0.5 h-4 w-4 shrink-0 text-on-surface-variant" aria-hidden="true" />
        <span
          class="line-clamp-2 text-body-md font-medium [overflow-wrap:anywhere]"
          :class="record.file_exists === false ? 'text-on-surface-variant line-through' : 'text-on-surface'"
          :title="record.file_name"
        >{{ record.file_name }}</span>
      </span>
      <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-body-sm text-on-surface-variant">
        <StatusChip :tone="status.tone">{{ status.label }}</StatusChip>
        <StatusChip v-if="record.file_exists === false" tone="danger">File missing</StatusChip>
        <span class="min-w-0 [overflow-wrap:anywhere]">{{ detail }}</span>
        <span class="whitespace-nowrap text-outline">{{ formatTransferDate(record.created_at) }}</span>
      </span>
    </span>

    <button
      v-if="expandable"
      type="button"
      class="flex h-9 w-9 shrink-0 cursor-pointer items-center justify-center rounded-full text-on-surface-variant hover:bg-surface-container-highest focus-visible:outline-2 focus-visible:outline-primary"
      :aria-expanded="expanded ? 'true' : 'false'"
      :aria-label="`${expanded ? 'Hide' : 'Show'} files in ${record.file_name}`"
      @click="emit('toggle', record.id)"
    >
      <ChevronDown v-if="expanded" class="h-5 w-5" aria-hidden="true" />
      <ChevronRight v-else class="h-5 w-5" aria-hidden="true" />
    </button>
  </div>
</template>
