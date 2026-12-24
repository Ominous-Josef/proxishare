<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { isDeviceOnline, type Device } from "../composables/useDevices";
import { MonitorSmartphone, Radar, Network, Activity, Loader2 } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import AppDialog from "./AppDialog.vue";
import DeviceRow from "./DeviceRow.vue";
import ActiveTransferRow from "./ActiveTransferRow.vue";
import { useSettings } from "../composables/useSettings";
import { isRecentlySeen } from "../utils/time";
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

const { transfers, sendFile } = useFileTransfer();
const { settings } = useSettings();

// The selected device's transfers show on its own page (beside this list on
// wide windows), so don't repeat them here.
const activeTransfers = computed(() => transfers.value.filter((t) => t.deviceId !== props.selectedId));

// Segregate devices based on active status/reachability
// Keep devices active if seen in the last 120 seconds (to account for slower 15s polling) or if they are currently selected
const activeDevices = computed(() => {
  return props.devices.filter(d => {
    const recentlySeen = isRecentlySeen(d.last_seen);
    return d.isReachable || recentlySeen || d.id === props.selectedId;
  });
});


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
  <div class="w-full shrink-0 select-none flex flex-col gap-6 [&>*]:shrink-0">
    
    <header class="flex flex-col gap-4">
      <div class="min-w-0">
        <h2 class="text-headline-xl font-headline-xl text-on-surface">Devices</h2>
        <p class="mt-1 text-body-md text-on-surface-variant [overflow-wrap:anywhere]">
          Visible to others as <span class="font-medium text-on-surface">{{ settings.device_name }}</span>
        </p>
      </div>
      <div class="flex flex-wrap items-center gap-3">
        <AppButton
          :disabled="isDiscovering"
          :variant="isDiscovering ? 'surface-variant' : 'primary'"
          class="group shrink-0"
          @click="emit('scan')"
        >
          <Radar :class="['h-5 w-5 shrink-0', isDiscovering ? 'animate-spin' : 'group-hover:animate-spin']" style="animation-duration: 3s" aria-hidden="true" />
          <span class="whitespace-nowrap">{{ isDiscovering ? "Scanning…" : "Scan" }}</span>
        </AppButton>
        <AppButton variant="outline" class="shrink-0" @click="openManualConnect">
          <Network class="h-5 w-5 shrink-0" aria-hidden="true" />
          <span class="whitespace-nowrap">Add by address</span>
        </AppButton>
      </div>
    </header>

    <section v-if="activeTransfers.length > 0" aria-labelledby="active-transfers-title" class="flex flex-col overflow-hidden rounded-2xl border border-white/5 bg-surface-container-low">
      <h3 id="active-transfers-title" class="flex items-center gap-2 border-b border-white/5 bg-primary/5 px-4 py-3 text-body-md font-medium text-primary sm:px-5">
        <Activity class="h-4 w-4" aria-hidden="true" />
        Active transfers
      </h3>
      <div class="flex flex-col divide-y divide-white/5">
        <ActiveTransferRow v-for="t in activeTransfers" :key="t.id" :transfer="t" />
      </div>
    </section>

    <!-- Active Devices -->
    <div>
      <h3 class="font-label-caps text-label-caps text-primary uppercase tracking-widest mb-4">Nearby Devices</h3>
      <div class="flex flex-col gap-3">
        <DeviceRow
          v-for="device in activeDevices"
          :key="device.id"
          :device="device"
          :online="isDeviceOnline(device)"
          :selected="device.id === selectedId"
          :drop-target="hoveredDeviceId === device.id"
          @select="emit('select', $event)"
          @pair="emit('pair', $event)"
        />

        <div v-if="activeDevices.length === 0" class="py-12 px-4 flex flex-col items-center justify-center text-on-surface-variant border border-dashed border-outline-variant/30 rounded-xl bg-surface-container-low gap-3">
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
    <div v-if="savedDevices.length > 0">
      <h3 class="font-label-caps text-label-caps text-on-surface-variant uppercase tracking-widest mb-4">Saved Devices</h3>
      <div class="flex flex-col gap-3">
        <DeviceRow
          v-for="device in savedDevices"
          :key="device.id"
          :device="device"
          :online="isDeviceOnline(device)"
          :selected="device.id === selectedId"
          :drop-target="hoveredDeviceId === device.id"
          @select="emit('select', $event)"
          @pair="emit('pair', $event)"
        />

        <div v-if="savedDevices.length === 0" class="py-12 px-4 flex flex-col items-center justify-center text-on-surface-variant border border-dashed border-outline-variant/20 rounded-xl bg-surface-container-lowest gap-3">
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
