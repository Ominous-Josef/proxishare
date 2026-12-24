<script setup lang="ts">
import { listen } from "@tauri-apps/api/event";
import { Clock, File, RefreshCw, Trash2 } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import AppDialog from "./AppDialog.vue";
import FileTreeView from "./FileTreeView.vue";
import TransferRow from "./TransferRow.vue";
import { transferColumns } from "./transferTable";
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
const isClearing = ref(false);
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

// Registered up front: hooks added after an await inside onMounted are never
// called, which leaked this listener and the observer on every visit.
let unlistenHistory: (() => void) | null = null;
let unmounted = false;
onUnmounted(() => {
  unmounted = true;
  unlistenHistory?.();
  observer?.disconnect();
});

onMounted(async () => {
  observer = new IntersectionObserver((entries) => {
    if (entries[0].isIntersecting && hasMore.value && !isLoading.value) {
      loadData(false);
    }
  }, { rootMargin: '200px' });
  if (loadMoreTrigger.value) observer.observe(loadMoreTrigger.value);

  const unlisten = await listen("history-updated", async () => {
    await loadData(true);
  });
  // Left while the listener was being set up.
  if (unmounted) unlisten();
  else unlistenHistory = unlisten;

  await loadData(true);
});

watch(loadMoreTrigger, (el: HTMLElement | null) => {
  if (observer) {
    observer.disconnect();
    if (el) observer.observe(el);
  }
});

const closeClearConfirm = () => {
  if (!isClearing.value) showClearConfirm.value = false;
};

const handleClearHistory = async () => {
  isClearing.value = true;
  try {
    await clearHistory();
    deviceHistory.value = [];
    showClearConfirm.value = false;
  } catch (e: unknown) {
    addToast(`Couldn't clear the history: ${String(e)}`, "error");
  } finally {
    isClearing.value = false;
  }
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
          {{ deviceId ? `History with ${deviceName || "this device"}` : "All devices" }}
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

        <!-- Table: two-line rows when narrow, columns from 880px (by its own width). -->
        <div v-if="displayHistory.length > 0" class="@container w-full">
          <div role="table" :aria-label="deviceId ? `History with ${deviceName || 'this device'}` : 'Transfer history'" class="w-full">
            <div role="rowgroup" class="hidden @min-[880px]:block">
              <div
                role="row"
                class="grid items-center gap-x-3 border-b border-white/5 px-4 py-2.5 text-label-caps font-label-caps uppercase text-on-surface-variant sm:px-5"
                :class="transferColumns(!deviceId)"
              >
                <span role="columnheader" class="col-span-2">Name</span>
                <span v-if="!deviceId" role="columnheader">Device</span>
                <span role="columnheader" class="text-right">Size</span>
                <span role="columnheader">Status</span>
                <span role="columnheader" class="text-right">When</span>
                <span role="columnheader"><span class="sr-only">Files</span></span>
              </div>
            </div>

            <TransitionGroup name="list" tag="div" role="rowgroup" class="relative flex w-full flex-col">
              <div v-for="record in displayHistory" :key="record.id" class="flex w-full flex-col border-b border-white/5 bg-surface-container-lowest transition-colors hover:bg-white/5">
                <TransferRow
                  :record="record"
                  :show-device="!deviceId"
                  :expandable="record.is_dir && !!record.folder_manifest"
                  :expanded="expandedHistory.has(record.id)"
                  @toggle="toggleHistory"
                />
                <div v-if="expandedHistory.has(record.id) && record.folder_manifest" role="row" class="border-t border-white/5 bg-surface-container-low/50 px-4 py-4 sm:px-6">
                  <div role="cell">
                    <FileTreeView :manifest="getParsedManifest(record.folder_manifest)" :force-completed="true" />
                  </div>
                </div>
              </div>
            </TransitionGroup>
          </div>
        </div>

        <!-- Load More Trigger -->
        <div ref="loadMoreTrigger" class="flex justify-center py-6 min-h-[60px]">
          <div v-if="isLoading && displayHistory.length > 0"
            class="w-6 h-6 rounded-full border-2 border-primary/30 border-t-primary animate-spin"></div>
        </div>
      </div>
    </div>
  </div>

  <AppDialog
    :open="showClearConfirm"
    title="Clear all transfer history?"
    description="This removes the list on this device only. Received files stay where they were saved."
    :icon="Trash2"
    @close="closeClearConfirm"
  >
    <template #actions>
      <AppButton variant="outline" :disabled="isClearing" @click="closeClearConfirm">Cancel</AppButton>
      <AppButton variant="danger" :disabled="isClearing" @click="handleClearHistory">
        {{ isClearing ? "Clearing…" : "Clear history" }}
      </AppButton>
    </template>
  </AppDialog>
</template>

<style scoped>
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
