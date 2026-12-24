<script setup lang="ts">
import { ref, onUnmounted, watch, computed } from "vue";
import { FileText, Folder, TriangleAlert } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import AppDialog from "./AppDialog.vue";
import { formatCountdown } from "../utils/time";
import { formatBytes } from "../utils/format";

const props = defineProps<{
  isOpen: boolean;
  transferId: string;
  fileName: string;
  fileSize: number;
  senderName: string;
  isDir?: boolean;
  fileCount?: number;
  subfolderCount?: number;
  topExtensions?: string[];
  fileExists?: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "accept", transferId: string, newName?: string): void;
  (e: "reject", transferId: string): void;
}>();

const newFileName = ref(props.fileName);

watch(() => props.fileName, (val) => {
  newFileName.value = val;
});

const timeLeft = ref(300); // 5 minutes
let timer: ReturnType<typeof setInterval> | null = null;


const directoryInfo = computed(() => {
  if (!props.isDir) return '';
  const fc = props.fileCount || 0;
  const sc = props.subfolderCount || 0;
  let text = '';
  
  if (fc === 0 && sc === 0) {
    text = 'Folder is empty.';
  } else if (sc === 0) {
    text = `Contains ${fc} file${fc !== 1 ? 's' : ''}.`;
  } else {
    text = `Contains ${fc} file${fc !== 1 ? 's' : ''} across ${sc} folder${sc !== 1 ? 's' : ''}.`;
  }
  
  if (fc > 0 && props.topExtensions && props.topExtensions.length > 0) {
    const exts = props.topExtensions.map(e => e.toUpperCase()).join(', ');
    text = text.replace('.', ` (Mostly ${exts}).`);
  }
  
  return text;
});

// An empty or unchanged name keeps the original (overwrite when it exists).
const newName = computed(() => {
  const name = newFileName.value.trim();
  return name && name !== props.fileName ? name : undefined;
});
const accept = () => emit("accept", props.transferId, newName.value);

const stopTimer = () => {
  if (timer) {
    clearInterval(timer);
    timer = null;
  }
};

const startTimer = () => {
  timeLeft.value = 300;
  timer = setInterval(() => {
    if (timeLeft.value > 0) {
      timeLeft.value--;
    } else {
      stopTimer();
      emit("reject", props.transferId);
    }
  }, 1000);
};

watch(() => props.isOpen, (val) => {
  if (val) {
    startTimer();
  } else {
    stopTimer();
  }
}, { immediate: true });

onUnmounted(() => {
  stopTimer();
});
</script>

<template>
  <AppDialog
    :open="isOpen"
    :title="`${senderName} wants to send you ${isDir ? 'a folder' : 'a file'}`"
    close-on="never"
  >
    <div class="flex items-center gap-3.5 rounded-2xl border border-surface-container-high bg-surface-container-lowest p-4">
      <span class="flex h-12 w-12 shrink-0 items-center justify-center rounded-[14px] bg-secondary/12 text-secondary" aria-hidden="true">
        <Folder v-if="isDir" class="h-[22px] w-[22px]" />
        <FileText v-else class="h-[22px] w-[22px]" />
      </span>
      <div class="flex min-w-0 flex-1 flex-col gap-0.5">
        <p class="text-body-lg font-semibold [overflow-wrap:anywhere]">{{ fileName }}</p>
        <p class="text-body-sm text-on-surface-variant">{{ formatBytes(fileSize) }}</p>
        <p v-if="isDir" class="text-body-sm text-on-surface-variant">{{ directoryInfo }}</p>
      </div>
    </div>

    <div v-if="fileExists" class="flex flex-col gap-2 rounded-2xl border border-warning/30 bg-warning/8 p-4">
      <p class="flex items-center gap-2 text-body-md font-semibold text-warning">
        <TriangleAlert class="h-4 w-4 shrink-0" aria-hidden="true" />
        {{ isDir ? "A folder" : "A file" }} with this name already exists
      </p>
      <label for="offer-new-name" class="text-body-sm text-on-surface-variant">
        Accepting overwrites it. To keep both, save this one under another name:
      </label>
      <input
        id="offer-new-name"
        v-model="newFileName"
        type="text"
        class="w-full rounded-xl border border-outline-variant bg-surface-container px-3 py-2 text-body-md text-on-surface outline-none transition-colors focus:border-primary"
        :placeholder="isDir ? 'New folder name' : 'New file name'"
        @keyup.enter="accept"
      />
    </div>

    <p class="text-body-sm text-on-surface-variant" aria-live="off">
      Declines automatically in
      <span class="font-code-display text-on-surface">{{ formatCountdown(timeLeft) }}</span>
    </p>

    <template #actions>
      <AppButton variant="outline" @click="emit('reject', transferId)">Decline</AppButton>
      <AppButton variant="primary" @click="accept">
        {{ fileExists && !newName ? "Overwrite" : "Accept" }}
      </AppButton>
    </template>
  </AppDialog>
</template>
