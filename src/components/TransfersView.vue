<script setup lang="ts">
import { listen } from "@tauri-apps/api/event";
import { Clock, File, RefreshCw, Trash2 } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import FileTreeView from "./FileTreeView.vue";
import TransferRow from "./TransferRow.vue";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import {
  TransferRecord,
  useFileTransfer,
} from "../composables/useFileTransfer";
import { useToast } from "../composables/useToast";

const props = defineProps<{
  deviceId?: string | null;
  deviceName?: string | null;
}>();

const { history, transfers, loadHistory, loadDeviceHistory, clearHistory } = useFileTransfer();
const { addToast } = useToast();
const deviceHistory = ref<TransferRecord[]>([]);
const isLoading = ref(false);
const showClearConfirm = ref(false);
const currentPage = ref(0);
const PAGE_SIZE = 20;
const hasMore = ref(true);
const loadMoreTrigger = ref<HTMLElement | null>(null);
let observer: IntersectionObserver | null = null;

const expandedHistory = ref<Set<string>>(new Set());

const toggleHistory = (id: string) => {
  if (expandedHistory.value.has(id)) {
    expandedHistory.value.delete(id);
  } else {
    expandedHistory.value.add(id);
  }
};

const getParsedManifest = (manifestStr?: string) => {
  if (!manifestStr) return [];
  try {
    return JSON.parse(manifestStr);
  } catch (e) {
    return [];
  }
};

const hasActiveTransfers = computed(() => {
  if (!props.deviceId) return false;
  return transfers.value.some(t => t.deviceId === props.deviceId && ['pending', 'in_progress', 'paused'].includes(t.status));
});

const displayHistory = computed(() => {
  const activeStatuses = ['pending', 'in_progress', 'paused'];
  const list = (props.deviceId ? deviceHistory.value : history.value) || [];
  return list.filter(r => r && !activeStatuses.includes(r.status));
});

const loadData = async (reset = false) => {
  if (reset) {
    currentPage.value = 0;
    hasMore.value = true;
  }

  if (!hasMore.value && !reset) return;

  isLoading.value = true;
  try {
    const offset = currentPage.value * PAGE_SIZE;
    let newRecords: TransferRecord[] = [];
    if (props.deviceId) {
      newRecords = await loadDeviceHistory(props.deviceId, PAGE_SIZE, offset);
      if (reset) deviceHistory.value = newRecords;
      else deviceHistory.value = [...deviceHistory.value, ...newRecords];
    } else {
      newRecords = await loadHistory(PAGE_SIZE, offset);
    }

    if (newRecords.length < PAGE_SIZE) {
      hasMore.value = false;
    }
    currentPage.value++;
  } catch (error) {
    addToast("Failed to load history: " + String(error), "error");
  } finally {
    isLoading.value = false;
  }
};

onMounted(async () => {
  await loadData(true);

  observer = new IntersectionObserver((entries) => {
    if (entries[0].isIntersecting && hasMore.value && !isLoading.value) {
      loadData(false);
    }
  }, { rootMargin: '200px' });

  const unlisten = await listen("history-updated", async () => {
    await loadData(true);
  });

  onUnmounted(() => {
    unlisten();
    if (observer) {
      observer.disconnect();
    }
  });
});

watch(loadMoreTrigger, (el: HTMLElement | null) => {
  if (observer) {
    observer.disconnect();
    if (el) observer.observe(el);
  }
});

const handleClearHistory = async () => {
  await clearHistory();
  deviceHistory.value = [];
  showClearConfirm.value = false;
};
</script>

<template>
  <div class="w-full h-full flex flex-col select-none">

    <!-- History Section -->
    <div class="w-full flex-1 flex flex-col">
      <!-- Header -->
      <div class="flex justify-between items-center px-6 py-4 border-b border-white/5 bg-surface-container/50">
        <h3 class="flex items-center gap-2 text-body-md font-medium text-on-surface">
          <Clock class="w-4 h-4 text-on-surface-variant" />
          {{ deviceId ? `History with ${deviceName || "Device"}` : "Transfer History" }}
        </h3>
        <div class="flex items-center gap-2">
          <AppButton v-if="deviceId" variant="surface" size="icon" @click="loadData(true)"
            :disabled="isLoading || hasActiveTransfers"
            :title="hasActiveTransfers ? 'Cannot sync while a transfer is active' : 'Sync History'">
            <RefreshCw class="w-4 h-4" :class="{ 'animate-spin': isLoading }" />
          </AppButton>
          <AppButton v-if="displayHistory.length > 0 && !deviceId" variant="danger-ghost" size="icon"
            @click="showClearConfirm = true" title="Clear history">
            <Trash2 class="w-4 h-4" />
          </AppButton>
        </div>
      </div>

      <!-- Content -->
      <div class="flex-1 overflow-y-auto">
        <!-- Loading (Initial) -->
        <div v-if="isLoading && displayHistory.length === 0"
          class="h-full flex flex-col items-center justify-center text-on-surface-variant/60 gap-4 py-12">
          <div class="w-8 h-8 rounded-full border-2 border-primary/30 border-t-primary animate-spin"></div>
          <span class="text-sm">Loading history...</span>
        </div>

        <!-- Empty -->
        <div v-else-if="displayHistory.length === 0 && !isLoading"
          class="h-full flex flex-col items-center justify-center text-on-surface-variant/50 gap-3 py-16">
          <File class="w-10 h-10 opacity-50" />
          <p class="text-sm">No completed transfers yet</p>
        </div>

        <!-- List -->
        <TransitionGroup name="list" tag="div" class="flex flex-col relative w-full">
          <div v-for="record in displayHistory" :key="record.id" class="flex flex-col w-full border-b border-white/5 bg-surface-container-lowest hover:bg-white/5 transition-colors">
            <TransferRow
              :record="record"
              :show-device="!deviceId"
              :expandable="record.is_dir && !!record.folder_manifest"
              :expanded="expandedHistory.has(record.id)"
              @toggle="toggleHistory"
            />

            <!-- Expanded Folder Tree -->
            <div v-if="expandedHistory.has(record.id) && record.folder_manifest"
              class="px-6 py-4 border-b border-white/5 bg-surface-container-low/50">
              <FileTreeView :manifest="getParsedManifest(record.folder_manifest)" :force-completed="true" />
            </div>
          </div>
        </TransitionGroup>

        <!-- Load More Trigger -->
        <div ref="loadMoreTrigger" class="flex justify-center py-6 min-h-[60px]">
          <div v-if="isLoading && displayHistory.length > 0"
            class="w-6 h-6 rounded-full border-2 border-primary/30 border-t-primary animate-spin"></div>
        </div>
      </div>
    </div>
  </div>

  <!-- Clear Confirmation Modal -->
  <Transition name="fade">
    <div v-if="showClearConfirm"
      class="absolute inset-0 z-50 flex items-center justify-center bg-background/80 backdrop-blur-sm"
      @click.self="showClearConfirm = false">
      <div
        class="bg-surface-container-high rounded-xl p-6 border border-white/10 shadow-2xl text-center max-w-sm w-full mx-4">
        <p class="text-on-surface mb-6 font-medium">Clear all transfer history?</p>
        <div class="flex gap-3 w-full pt-2">
          <AppButton variant="surface" class="flex-1" @click="showClearConfirm = false">
            Cancel
          </AppButton>
          <AppButton variant="danger" class="flex-1" @click="handleClearHistory">
            Clear All
          </AppButton>
        </div>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

@keyframes shimmer {
  0% {
    transform: translateX(-100%);
  }

  100% {
    transform: translateX(100%);
  }
}

.list-enter-active,
.list-leave-active {
  transition: all 0.4s ease;
}
.list-enter-from,
.list-leave-to {
  opacity: 0;
  transform: translateY(-20px);
}
.list-leave-active {
  position: absolute;
}
</style>
