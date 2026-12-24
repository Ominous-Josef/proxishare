<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Device } from "../composables/useDevices";
import { MonitorSmartphone, Radar, Network, Activity, Upload, Download, PauseCircle, PlayCircle, XCircle, Loader2 } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import AppDialog from "./AppDialog.vue";
import DeviceRow from "./DeviceRow.vue";
import { formatTimeRemaining, isRecentlySeen } from "../utils/time";
import { useFileTransfer } from "../composables/useFileTransfer";
import { getCurrentWebview } from "@tauri-apps/api/webview";

const props = defineProps<{
  devices: Device[];
  selectedId: string | null;
  isDiscovering: boolean;
}>();

const emit = defineEmits<{
  (e: "select", id: string): void;
  (e: "pair", id: string): void;
  (e: "scan"): void;
}>();

const { transfers, pauseTransfer, resumeTransfer, cancelTransfer, sendFile } = useFileTransfer();

const activeTransfers = computed(() => transfers.value);

const formatSpeed = (bps: number) => {
  if (bps === 0) return "-- MB/s";
  return (bps / (1024 * 1024)).toFixed(1) + " MB/s";
};

// Segregate devices based on active status/reachability
// Keep devices active if seen in the last 120 seconds (to account for slower 15s polling) or if they are currently selected
const activeDevices = computed(() => {
  return props.devices.filter(d => {
    const recentlySeen = isRecentlySeen(d.last_seen);
    return d.isReachable || recentlySeen || d.id === props.selectedId;
  });
});

/** Reachable now, or announced on the network recently. */
const isOnline = (d: Device) => Boolean(d.isReachable) || isRecentlySeen(d.last_seen);

const savedDevices = computed(() => {
  return props.devices.filter(d => {
    const recentlySeen = isRecentlySeen(d.last_seen);
    return !d.isReachable && !recentlySeen && d.id !== props.selectedId;
  });
});

const showManualConnect = ref(false);
const manualIp = ref("");
const isConnecting = ref(false);
const manualConnectError = ref("");

const openManualConnect = () => {
  manualConnectError.value = "";
  showManualConnect.value = true;
};

// Not while connecting: the result would land in a dialog that's gone.
const closeManualConnect = () => {
  if (isConnecting.value) return;
  showManualConnect.value = false;
};

const connectManually = async () => {
  const ip = manualIp.value.trim();
  if (!ip || isConnecting.value) return;
  isConnecting.value = true;
  manualConnectError.value = "";
  try {
    await invoke("add_device_manually", { ip });
    showManualConnect.value = false;
    manualIp.value = "";
  } catch (e: unknown) {
    manualConnectError.value = typeof e === "string" ? e : "Couldn't connect to that address.";
  } finally {
    isConnecting.value = false;
  }
};

const hoveredDeviceId = ref<string | null>(null);
let unlistenDrop: (() => void) | null = null;


onMounted(async () => {
  unlistenDrop = await getCurrentWebview().onDragDropEvent(async (event) => {
    if (event.payload.type === 'enter' || event.payload.type === 'over') {
      // Find which device card we are hovering over using screen coordinates
      const logicalX = event.payload.position.x / window.devicePixelRatio;
      const logicalY = event.payload.position.y / window.devicePixelRatio;
      const el = document.elementFromPoint(logicalX, logicalY);
      const card = el?.closest('[data-device-id]');
      if (card) {
        hoveredDeviceId.value = card.getAttribute('data-device-id');
      } else {
        hoveredDeviceId.value = null;
      }
    } else if (event.payload.type === 'leave') {
      hoveredDeviceId.value = null;
    } else if (event.payload.type === 'drop') {
      const targetId = hoveredDeviceId.value;
      hoveredDeviceId.value = null;
      if (targetId) {
        const targetDevice = props.devices.find(d => d.id === targetId);
        if (targetDevice) {
           for (const path of event.payload.paths) {
             const isFolder = await invoke<boolean>("is_dir", { path }).catch(() => false);
             await sendFile(targetId, path, targetDevice.ip, targetDevice.port, isFolder);
           }
        }
      }
    }
  });
});

onUnmounted(() => {
  if (unlistenDrop) unlistenDrop();
});
</script>

<template>
  <div class="w-full mt-4 pb-24 shrink-0 select-none flex flex-col gap-8">
    
    <!-- Header Section -->
    <div class="flex flex-col md:flex-row md:items-end justify-between gap-6">
      <div>
        <h2 class="font-headline-xl text-headline-xl text-on-surface mb-2 tracking-tight">Known Devices</h2>
        <p class="font-body-md text-body-md text-on-surface-variant max-w-lg">
          Manage permissions, review connection history, and configure trusted devices on your local network.
        </p>
      </div>
      <div class="flex flex-wrap items-center gap-3">
        <AppButton 
          @click="openManualConnect"
          variant="outline"
          class="flex items-center gap-2 shrink-0 border-outline/50 hover:bg-surface-variant/30"
        >
          <Network class="w-5 h-5 shrink-0" />
          <span class="whitespace-nowrap">Add by address</span>
        </AppButton>
        <AppButton 
          @click="emit('scan')"
          :disabled="isDiscovering"
          :variant="isDiscovering ? 'surface-variant' : 'primary'"
          class="flex items-center gap-2 group shrink-0"
        >
          <Radar :class="['w-5 h-5 shrink-0', isDiscovering ? 'animate-spin' : 'group-hover:animate-spin']" style="animation-duration: 3s;" />
          <span class="whitespace-nowrap">{{ isDiscovering ? 'Scanning…' : 'Scan' }}</span>
        </AppButton>
      </div>
    </div>

    <!-- Active Transfers -->
    <div v-if="activeTransfers.length > 0" class="w-full bg-surface-container-low border border-white/5 rounded-2xl flex flex-col overflow-hidden">
      <div class="flex justify-between items-center px-6 py-4 border-b border-white/5 bg-primary/5">
        <h3 class="flex items-center gap-2 text-body-md font-medium text-primary">
          <Activity class="w-4 h-4" />
          Active Transfers
        </h3>
      </div>
      
      <div class="flex flex-col">
        <div v-for="t in activeTransfers" :key="t.id" class="flex flex-col gap-3 px-6 py-5 border-b border-white/5">
          <div class="flex items-center justify-between">
            <div class="flex items-center gap-4 min-w-0">
              <div class="w-10 h-10 rounded-xl flex items-center justify-center shrink-0" :class="t.direction === 'send' ? 'bg-primary/10 text-primary' : 'bg-secondary/10 text-secondary'">
                <Upload v-if="t.direction === 'send'" class="w-5 h-5" />
                <Download v-else class="w-5 h-5" />
              </div>
              <div class="flex flex-col min-w-0">
                <span class="text-body-lg font-medium text-on-surface truncate">{{ t.fileName }}</span>
                <span class="text-xs text-on-surface-variant flex items-center gap-2">
                  <span v-if="t.status === 'in_progress' && t.timeRemaining && t.timeRemaining > 0">
                    {{ formatTimeRemaining(t.timeRemaining) }} remaining
                  </span>
                  <span v-else-if="t.status === 'paused'">Paused</span>
                  <span v-else-if="t.status === 'cancelled'">Cancelled</span>
                  <span v-else-if="t.status === 'completed'">Completed</span>
                  <span v-else-if="t.status === 'failed'">Failed</span>
                  
                  <span v-if="t.status === 'in_progress'" class="w-1 h-1 rounded-full bg-outline-variant/50"></span>
                  <span v-if="t.status === 'in_progress' && t.speed && t.speed > 0">{{ formatSpeed(t.speed) }}</span>
                </span>
              </div>
            </div>
            
            <div class="flex items-center gap-2 shrink-0">
              <!-- Controls -->
              <AppButton 
                v-if="t.status === 'in_progress'" 
                variant="surface" 
                size="icon" 
                @click="pauseTransfer(t.id)" 
                title="Pause"
              >
                <PauseCircle class="w-5 h-5" />
              </AppButton>
              <AppButton 
                v-if="t.status === 'paused'" 
                variant="surface" 
                size="icon" 
                @click="resumeTransfer(t.id)" 
                title="Resume"
              >
                <PlayCircle class="w-5 h-5 text-primary" />
              </AppButton>
              <AppButton 
                v-if="['in_progress', 'paused'].includes(t.status)" 
                variant="danger-ghost" 
                size="icon" 
                @click="cancelTransfer(t.id)" 
                title="Cancel"
              >
                <XCircle class="w-5 h-5" />
              </AppButton>
            </div>
          </div>
          
          <div class="w-full flex items-center gap-4">
            <div class="flex-1 bg-surface-container-highest rounded-full h-2 overflow-hidden">
              <div :class="[t.status === 'completed' ? 'bg-success' : t.status === 'failed' ? 'bg-danger' : t.status === 'paused' ? 'bg-on-surface-variant/50' : 'bg-primary']" class="h-full transition-all duration-300 relative" :style="{ width: t.progress + '%' }">
                 <div v-if="t.status === 'in_progress'" class="absolute inset-0 bg-white/20 w-full animate-[shimmer_2s_infinite]"></div>
              </div>
            </div>
            <span class="text-xs font-bold text-on-surface min-w-[36px] text-right">{{ t.progress.toFixed(0) }}%</span>
          </div>
        </div>
      </div>
    </div>

    <!-- Active Devices -->
    <div>
      <h3 class="font-label-caps text-label-caps text-primary uppercase tracking-widest mb-4">Nearby Devices</h3>
      <div class="grid grid-cols-1 lg:grid-cols-2 gap-3">
        <DeviceRow
          v-for="device in activeDevices"
          :key="device.id"
          :device="device"
          :online="isOnline(device)"
          :selected="device.id === selectedId"
          :drop-target="hoveredDeviceId === device.id"
          @select="emit('select', $event)"
          @pair="emit('pair', $event)"
        />

        <div v-if="activeDevices.length === 0" class="col-span-full py-12 flex flex-col items-center justify-center text-on-surface-variant border border-dashed border-outline-variant/30 rounded-xl bg-surface-container-low gap-3">
          <Radar class="w-12 h-12 text-primary/40 opacity-70 mb-2" />
          <h4 class="font-body-lg font-semibold text-on-surface">No devices found</h4>
          <p class="text-body-sm text-center max-w-sm mb-4">Make sure ProxiShare is running and discoverable on other devices in your local network.</p>
          <AppButton @click="emit('scan')" variant="outline" size="sm" class="text-primary border-primary/30 hover:bg-primary/10">
            Scan Again
          </AppButton>
        </div>

      </div>
    </div>

    <!-- Saved Devices -->
    <div v-if="savedDevices.length > 0" class="mt-8">
      <h3 class="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-widest mb-4">Saved Devices</h3>
      <div class="grid grid-cols-1 lg:grid-cols-2 gap-3">
        <DeviceRow
          v-for="device in savedDevices"
          :key="device.id"
          :device="device"
          :online="isOnline(device)"
          :selected="device.id === selectedId"
          :drop-target="hoveredDeviceId === device.id"
          @select="emit('select', $event)"
          @pair="emit('pair', $event)"
        />

        <div v-if="savedDevices.length === 0" class="col-span-full py-12 flex flex-col items-center justify-center text-on-surface-variant border border-dashed border-outline-variant/20 rounded-xl bg-surface-container-lowest gap-3">
          <MonitorSmartphone class="w-10 h-10 text-on-surface-variant/30 mb-2" />
          <h4 class="font-body-md font-semibold text-on-surface-variant">No saved devices</h4>
          <p class="text-body-sm text-center">Devices you pair with will appear here for easy access later.</p>
        </div>

      </div>
    </div>
    
    <AppDialog
      :open="showManualConnect"
      title="Add a device by address"
      description="For a device that doesn't show up on its own, for example on another part of the network. Find its address in ProxiShare's Settings → Diagnostics on that device."
      :icon="Network"
      @close="closeManualConnect"
    >
      <form id="manual-connect-form" class="flex flex-col gap-2" @submit.prevent="connectManually">
        <label for="manual-ip" class="text-body-md font-medium">IP address</label>
        <input
          id="manual-ip"
          v-model="manualIp"
          type="text"
          inputmode="decimal"
          autocomplete="off"
          spellcheck="false"
          placeholder="192.168.0.100"
          autofocus
          :disabled="isConnecting"
          :aria-invalid="manualConnectError ? 'true' : undefined"
          :aria-describedby="manualConnectError ? 'manual-ip-error' : undefined"
          class="w-full rounded-xl border border-outline-variant bg-surface-container-lowest px-4 py-3 font-code-display text-body-lg text-on-surface outline-none transition-colors placeholder:text-outline focus:border-primary disabled:opacity-60 aria-invalid:border-danger"
        />
        <p v-if="manualConnectError" id="manual-ip-error" class="text-body-sm text-danger [overflow-wrap:anywhere]" role="alert">
          {{ manualConnectError }}
        </p>
      </form>
      <template #actions>
        <AppButton variant="outline" :disabled="isConnecting" @click="closeManualConnect">Cancel</AppButton>
        <AppButton type="submit" form="manual-connect-form" variant="primary" :disabled="isConnecting || !manualIp.trim()">
          <Loader2 v-if="isConnecting" class="h-4 w-4 animate-spin" aria-hidden="true" />
          {{ isConnecting ? "Connecting…" : "Connect" }}
        </AppButton>
      </template>
    </AppDialog>
  </div>
</template>

<style scoped>
@reference "../style.css";
</style>
