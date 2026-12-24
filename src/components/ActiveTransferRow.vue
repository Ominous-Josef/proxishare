<script setup lang="ts">
/**
 * One running (or just-finished) transfer: what and which way, how far,
 * how fast, and pause/resume/cancel. Folders can show their live file tree.
 */
import { computed } from "vue";
import { Download, Pause, Play, Upload, X } from "lucide-vue-next";
import type { Transfer } from "../composables/useFileTransfer";
import { useFileTransfer } from "../composables/useFileTransfer";
import { formatBytes, formatSpeed } from "../utils/format";
import { formatTimeRemaining } from "../utils/time";
import AppButton from "./AppButton.vue";
import FileTreeView from "./FileTreeView.vue";

const props = defineProps<{
  transfer: Transfer;
  /** Show a folder's files as they arrive (the device page has room for it). */
  showFiles?: boolean;
}>();

const { pauseTransfer, resumeTransfer, cancelTransfer } = useFileTransfer();

const sending = computed(() => props.transfer.direction === "send");
const running = computed(() => props.transfer.status === "in_progress");
const stoppable = computed(() => ["in_progress", "paused"].includes(props.transfer.status));
const percent = computed(() => Math.min(100, Math.max(0, Math.round(props.transfer.progress))));

const STATUS_WORDS: Partial<Record<Transfer["status"], string>> = {
  pending: "Waiting",
  preparing: "Preparing",
  paused: "Paused",
  completed: "Done",
  partial_success: "Partly done",
  failed: "Failed",
  cancelled: "Cancelled",
};

const detail = computed(() => {
  const t = props.transfer;
  const parts = [`${formatBytes(t.bytesTransferred)} of ${formatBytes(t.totalBytes)}`];
  if (running.value) {
    if (t.speed) parts.push(formatSpeed(t.speed));
    if (t.timeRemaining && t.timeRemaining > 0) parts.push(`${formatTimeRemaining(t.timeRemaining)} left`);
  } else {
    const word = STATUS_WORDS[t.status];
    if (word) parts.push(word);
  }
  return parts.join(" · ");
});

const barClass = computed(() => {
  switch (props.transfer.status) {
    case "completed":
      return "bg-success";
    case "failed":
      return "bg-danger";
    case "partial_success":
      return "bg-warning";
    case "paused":
    case "cancelled":
      return "bg-outline";
    default:
      return "bg-primary";
  }
});
</script>

<template>
  <div class="flex flex-col gap-3 px-4 py-4 sm:px-5">
    <div class="flex items-center gap-3">
      <span
        class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl"
        :class="sending ? 'bg-primary/12 text-primary' : 'bg-secondary/12 text-secondary'"
        aria-hidden="true"
      >
        <Upload v-if="sending" class="h-5 w-5" />
        <Download v-else class="h-5 w-5" />
      </span>
      <div class="flex min-w-0 flex-1 flex-col gap-0.5">
        <p class="truncate text-body-md font-medium text-on-surface" :title="transfer.fileName">
          {{ sending ? "Sending" : "Receiving" }} {{ transfer.fileName }}
        </p>
        <p class="text-body-sm text-on-surface-variant">{{ detail }}</p>
      </div>
      <span class="shrink-0 text-body-sm font-semibold tabular-nums text-on-surface">{{ percent }}%</span>
      <div class="flex shrink-0 items-center gap-1">
        <AppButton v-if="running" variant="ghost" size="icon" :aria-label="`Pause ${transfer.fileName}`" title="Pause" @click="pauseTransfer(transfer.id)">
          <Pause class="h-5 w-5" aria-hidden="true" />
        </AppButton>
        <AppButton v-else-if="transfer.status === 'paused'" variant="ghost" size="icon" :aria-label="`Resume ${transfer.fileName}`" title="Resume" @click="resumeTransfer(transfer.id)">
          <Play class="h-5 w-5 text-primary" aria-hidden="true" />
        </AppButton>
        <AppButton v-if="stoppable" variant="danger-ghost" size="icon" :aria-label="`Cancel ${transfer.fileName}`" title="Cancel" @click="cancelTransfer(transfer.id)">
          <X class="h-5 w-5" aria-hidden="true" />
        </AppButton>
      </div>
    </div>

    <div
      class="h-1.5 w-full overflow-hidden rounded-full bg-surface-container-highest"
      role="progressbar"
      :aria-label="`${transfer.fileName} progress`"
      :aria-valuenow="percent"
      aria-valuemin="0"
      aria-valuemax="100"
    >
      <div class="h-full rounded-full transition-[width] duration-300" :class="barClass" :style="{ width: `${percent}%` }"></div>
    </div>

    <div
      v-if="showFiles && transfer.folderManifest?.length"
      class="custom-scrollbar max-h-[300px] overflow-y-auto border-t border-white/5 pt-3"
    >
      <FileTreeView
        :manifest="transfer.folderManifest"
        :current-file-path="transfer.currentFilePath"
        :current-file-sent="transfer.currentFileSent"
        :current-file-total="transfer.currentFileTotal"
      />
    </div>
  </div>
</template>
