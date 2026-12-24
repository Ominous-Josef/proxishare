<script setup lang="ts">
/**
 * One past transfer, as a row of the history table (TransfersView provides
 * the table and its @container). The same cells take two layouts, chosen by
 * the table's width rather than the window's:
 * - under 880px: the name on its own line (up to two lines), then the status,
 *   device, size and time wrapping below it
 * - 880px and up: columns (Name, Device, Size, Status, When)
 * Folders can be expanded to show their files.
 */
import { computed } from "vue";
import { ChevronDown, ChevronRight, Download, File, Folder, Upload } from "lucide-vue-next";
import type { TransferRecord } from "../composables/useFileTransfer";
import { formatBytes } from "../utils/format";
import { formatTransferDate } from "../utils/time";
import StatusChip, { type ChipTone } from "./StatusChip.vue";
import { transferColumns } from "./transferTable";

const props = defineProps<{
  record: TransferRecord;
  /** The Device column (the all-devices history); off on a device's own page. */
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

// Narrow rows: a faint "·" before an item, so the wrapped line reads in parts.
const SEPARATED = "before:mr-2 before:text-outline before:content-['·'] @min-[880px]:before:content-none";

// Unfinished transfers say how far they got.
const size = computed(() => {
  const r = props.record;
  return r.status === "completed" || r.bytes_transferred >= r.total_size
    ? formatBytes(r.total_size)
    : `${formatBytes(r.bytes_transferred)} of ${formatBytes(r.total_size)}`;
});
</script>

<template>
  <div
    role="row"
    class="grid grid-cols-[2.5rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 px-4 py-3 sm:px-5 @min-[880px]:gap-y-0"
    :class="transferColumns(!!showDevice)"
  >
    <!-- Direction: told in words inside the name cell, so not a cell itself. -->
    <span
      class="row-span-2 flex h-10 w-10 items-center justify-center self-start rounded-xl @min-[880px]:row-span-1 @min-[880px]:h-8 @min-[880px]:w-8 @min-[880px]:self-center @min-[880px]:rounded-[10px]"
      :class="sent ? 'bg-primary/12 text-primary' : 'bg-secondary/12 text-secondary'"
      aria-hidden="true"
    >
      <Upload v-if="sent" class="h-5 w-5 @min-[880px]:h-4 @min-[880px]:w-4" />
      <Download v-else class="h-5 w-5 @min-[880px]:h-4 @min-[880px]:w-4" />
    </span>

    <div role="cell" class="flex min-w-0 flex-col">
      <span class="flex min-w-0 items-start gap-1.5">
        <Folder v-if="record.is_dir" class="mt-0.5 h-4 w-4 shrink-0 text-on-surface-variant @min-[880px]:hidden" aria-hidden="true" />
        <File v-else class="mt-0.5 h-4 w-4 shrink-0 text-on-surface-variant @min-[880px]:hidden" aria-hidden="true" />
        <span
          class="line-clamp-2 text-body-md font-medium [overflow-wrap:anywhere] @min-[880px]:line-clamp-1"
          :class="record.file_exists === false ? 'text-on-surface-variant line-through' : 'text-on-surface'"
          :title="record.file_name"
        >{{ record.file_name }}</span>
      </span>
      <span class="sr-only">{{ sent ? "Sent" : "Received" }}</span>
      <span class="hidden text-xs leading-4 text-on-surface-variant @min-[880px]:block" aria-hidden="true">
        {{ record.is_dir ? "Folder" : "File" }}
      </span>
    </div>

    <!-- Narrow: one wrapping line under the name. Wide: dissolves, so its cells become columns. -->
    <div class="col-start-2 flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-body-sm text-on-surface-variant @min-[880px]:contents">
      <div v-if="showDevice" role="cell" class="min-w-0 [overflow-wrap:anywhere] @min-[880px]:truncate">
        <span class="@min-[880px]:hidden">{{ sent ? "To " : "From " }}</span>{{ record.device_name || "a device" }}
      </div>
      <div role="cell" class="whitespace-nowrap @min-[880px]:text-right @min-[880px]:font-code-display" :class="showDevice ? SEPARATED : ''">
        <span v-if="!showDevice" class="@min-[880px]:hidden" aria-hidden="true">{{ sent ? "Sent · " : "Received · " }}</span>{{ size }}
      </div>
      <div role="cell" class="order-first flex flex-wrap items-center gap-1 @min-[880px]:order-none">
        <StatusChip :tone="status.tone">{{ status.label }}</StatusChip>
        <StatusChip v-if="record.file_exists === false" tone="danger">File missing</StatusChip>
      </div>
      <div role="cell" class="whitespace-nowrap text-outline @min-[880px]:text-right" :class="SEPARATED">
        {{ formatTransferDate(record.created_at) }}
      </div>
    </div>

    <div role="cell" class="col-start-3 row-span-2 row-start-1 @min-[880px]:col-start-auto @min-[880px]:row-span-1 @min-[880px]:row-start-auto">
      <button
        v-if="expandable"
        type="button"
        class="flex h-9 w-9 cursor-pointer items-center justify-center rounded-full text-on-surface-variant hover:bg-surface-container-highest focus-visible:outline-2 focus-visible:outline-primary"
        :aria-expanded="expanded ? 'true' : 'false'"
        :aria-label="`${expanded ? 'Hide' : 'Show'} files in ${record.file_name}`"
        @click="emit('toggle', record.id)"
      >
        <ChevronDown v-if="expanded" class="h-5 w-5" aria-hidden="true" />
        <ChevronRight v-else class="h-5 w-5" aria-hidden="true" />
      </button>
    </div>
  </div>
</template>
