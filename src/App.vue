<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { confirm } from "@tauri-apps/plugin-dialog";

import { computed, nextTick, onMounted, ref, watchEffect } from "vue";
import DeviceList from "./components/DeviceList.vue";
import DeviceDetailsView from "./components/DeviceDetailsView.vue";
import PairingDialog from "./components/PairingDialog.vue";
import SettingsView from "./components/SettingsView.vue";
import TransfersView from "./components/TransfersView.vue";
import FileAcceptDialog from "./components/FileAcceptDialog.vue";
import AppButton from "./components/AppButton.vue";
import AppDialog from "./components/AppDialog.vue";
import ToastNotification from "./components/ToastNotification.vue";
import UpdateBanner from "./components/UpdateBanner.vue";
import { useUpdates } from "./composables/useUpdates";
import { useDevices } from "./composables/useDevices";
import { useToast } from "./composables/useToast";
import { useSettings } from "./composables/useSettings";
import { Share2, Settings, Clock, KeyRound } from "lucide-vue-next";

type View = "devices" | "transfers" | "settings" | "device-details";

const { devices, isDiscovering, refreshDevices, triggerScan } = useDevices();
const { addToast } = useToast();
const { settings, loadSettings } = useSettings();
const selectedId = ref<string | null>(null);
const currentView = ref<View>("devices");

const pairingRequest = ref<{
  device: { id: string; name: string };
  isOpen: boolean;
} | null>(null);
// Requests that arrived while the dialog was busy with another device. A new
// request never replaces the one the user is typing a code for.
const pairingQueue = ref<{ id: string; name: string }[]>([]);

const closePairingDialog = async () => {
  if (pairingRequest.value) pairingRequest.value.isOpen = false;
  const next = pairingQueue.value.shift();
  if (next) {
    // Let the dialog see it close, so it clears the typed code.
    await nextTick();
    pairingRequest.value = { device: next, isOpen: true };
  }
};
// A pairing we started: show this code until the other user types it.
const outgoingPairing = ref<{ deviceId: string; code: string } | null>(null);
const outgoingPairingName = computed(
  () => devices.value.find((d) => d.id === outgoingPairing.value?.deviceId)?.name ?? "the other device",
);

const fileOffer = ref<{
  isOpen: boolean;
  transferId: string;
  fileName: string;
  fileSize: number;
  senderId: string;
  senderName: string;
  isDir?: boolean;
  fileCount?: number;
  subfolderCount?: number;
  topExtensions?: string[];
  fileExists?: boolean;
} | null>(null);

const selectedDevice = computed(
  () => devices.value.find((d) => d.id === selectedId.value) || null
);

const handleSelect = (id: string) => {
  selectedId.value = id;
  if (id) {
    currentView.value = 'device-details';
  }
};

const handlePair = async (id: string) => {
  const device = devices.value.find((d) => d.id === id);
  if (device) {
    try {
      console.log("[Pairing] Requesting pairing with device:", id);
      const code = await invoke<string>("request_pairing", {
        deviceId: id,
        ip: device.ip,
        port: device.port,
      });
      console.log("[Pairing] Pairing initiated, code:", code);
      outgoingPairing.value = { deviceId: id, code };
      await refreshDevices();
      handleSelect(id);
    } catch (e) {
      console.error("[Pairing] Failed:", e);
      addToast("Failed to pair device: " + e, "error");
    }
  }
};

const pairingBusy = ref(false);
const handlePairConfirm = async (code: string) => {
  const request = pairingRequest.value;
  if (!request || code.length !== 6 || pairingBusy.value) return;
  pairingBusy.value = true;
  try {
    console.log("[Pairing] Accepting pairing for device:", request.device.id);
    const name = await invoke<string>("accept_pairing", { deviceId: request.device.id, code });
    await closePairingDialog();
    addToast(`Paired with ${name}`, "success");
    await refreshDevices();
    handleSelect(request.device.id);
  } catch (e) {
    console.error("[Pairing] Accept failed:", e);
    const message = String(e);
    addToast(message, "error");
    // Wrong code: let the user retry. Anything else ends the request.
    if (!message.startsWith("Wrong pairing code")) {
      await closePairingDialog();
    }
  } finally {
    pairingBusy.value = false;
  }
};

const cancelOutgoingPairing = async () => {
  const pairing = outgoingPairing.value;
  if (!pairing) return;
  outgoingPairing.value = null;
  try {
    await invoke("cancel_pairing", { deviceId: pairing.deviceId });
  } catch (e) {
    console.error("[Pairing] Cancel failed:", e);
  }
};

const handleForget = async (id: string) => {
  const device = devices.value.find((d) => d.id === id);
  const ok = await confirm(
    `Forget ${device?.name ?? "this device"}? You'll need to pair again to exchange files. Transfer history is kept.`,
    { title: "Forget device", kind: "warning" }
  );
  if (!ok) return;
  try {
    await invoke("forget_device", { deviceId: id });
    addToast(`Forgot ${device?.name ?? "device"}`, "success");
    await refreshDevices();
  } catch (e) {
    addToast("Failed to forget device: " + e, "error");
  }
};

const handlePairCancel = async () => {
  const request = pairingRequest.value;
  if (!request) return;
  await closePairingDialog();
  try {
    await invoke("reject_pairing", { deviceId: request.device.id });
  } catch (e) {
    console.error("[Pairing] Reject failed:", e);
  }
};

onMounted(async () => {
  useUpdates().init();
  await loadSettings();
  
  const applyTheme = (theme: string) => {
    const isDark = theme === 'dark' || (theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches);
    if (isDark) {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
  };

  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
    if (settings.value.theme === 'system') {
      applyTheme('system');
    }
  });

  watchEffect(() => {
    if (settings.value) {
      applyTheme(settings.value.theme);
    }
  });

  await listen("pairing-request", (event: any) => {
    const device = event.payload.device;
    const current = pairingRequest.value;
    if (current?.isOpen) {
      if (current.device.id !== device.id && !pairingQueue.value.some((d) => d.id === device.id)) {
        pairingQueue.value.push(device);
      }
      return;
    }
    pairingRequest.value = { device, isOpen: true };
  });

  // The other device answered a pairing request we sent.
  await listen("pairing-result", async (event: any) => {
    const { deviceId, deviceName, accepted, reason } = event.payload;
    if (outgoingPairing.value?.deviceId === deviceId) {
      outgoingPairing.value = null;
    }
    if (accepted) {
      addToast(`Paired with ${deviceName}`, "success");
    } else {
      addToast(reason || "Pairing did not complete", "error");
    }
    await refreshDevices();
  });

  // The device that asked to pair gave up, or the request expired.
  await listen("pairing-cancelled", async (event: any) => {
    const { deviceId, reason } = event.payload;
    pairingQueue.value = pairingQueue.value.filter((d) => d.id !== deviceId);
    const request = pairingRequest.value;
    if (request && request.device.id === deviceId && request.isOpen) {
      addToast(reason || "Pairing was cancelled", "error");
      await closePairingDialog();
    }
  });

  await listen("file-auto-accepted", (event: any) => {
    const { fileName, senderName } = event.payload;
    addToast(`Receiving ${fileName} from ${senderName}`, "success");
  });

  // Sending stopped before it began, e.g. the device failed the identity check.
  await listen("send-failed", (event: any) => {
    addToast(String(event.payload.message), "error");
  });

  await listen("file-offer-received", (event: any) => {
    fileOffer.value = {
      isOpen: true,
      transferId: event.payload.transferId,
      fileName: event.payload.fileName,
      fileSize: event.payload.fileSize,
      senderId: event.payload.senderId,
      senderName: event.payload.senderName || "Unknown Device",
      isDir: event.payload.isDir,
      fileCount: event.payload.fileCount,
      subfolderCount: event.payload.subfolderCount,
      topExtensions: event.payload.topExtensions,
      fileExists: event.payload.fileExists,
    };
  });
});

const handleAcceptFile = async (transferId: string, newName?: string) => {
  if (!fileOffer.value) return;
  const senderId = fileOffer.value.senderId;

  try {
    await invoke("accept_file_offer", { transferId, newName });
    fileOffer.value.isOpen = false;
    if (senderId) {
      handleSelect(senderId);
    }
  } catch (e) {
    // Keep the dialog open so an invalid name can be corrected.
    console.error("Failed to accept file:", e);
    addToast(String(e), "error");
  }
};

const handleRejectFile = async (transferId: string) => {
  if (fileOffer.value) fileOffer.value.isOpen = false;
  try {
    await invoke("reject_file_offer", { transferId });
  } catch (e) {
    console.error("Failed to reject file:", e);
  }
};


</script>

<template>
  <div class="h-screen w-screen flex bg-surface-dim text-on-background overflow-hidden font-body-md select-none">
    <ToastNotification />
    
    <!-- Side Rail Navigation -->
    <nav class="w-16 bg-surface-container-low border-r border-outline-variant/20 flex flex-col items-center py-4 z-10 shrink-0">
      <div class="mb-6">
        <img src="/app-icon.png" alt="Logo" class="w-8 h-8 object-contain drop-shadow-md" />
      </div>

      <div class="flex flex-col gap-4">
        <!-- Share -->
        <button
          @click="currentView = 'devices'"
          :class="[
            'relative p-3 rounded-xl flex items-center justify-center group transition-colors',
            currentView === 'devices' ? 'bg-primary/10 text-primary' : 'text-on-surface-variant hover:text-on-surface hover:bg-surface-variant/50'
          ]"
          title="Share"
        >
          <Share2 class="w-6 h-6 stroke-[1.5]" :class="currentView === 'devices' ? 'stroke-2' : ''" />
          <div v-if="currentView === 'devices'" class="absolute inset-y-2 -left-4 w-1 bg-primary rounded-r-full"></div>
        </button>

        <!-- History -->
        <button
          @click="currentView = 'transfers'"
          class="p-3 rounded-xl transition-all duration-300 relative group flex items-center justify-center"
          :class="
            currentView === 'transfers' ? 'bg-primary/10 text-primary' : 'text-on-surface-variant hover:text-on-surface hover:bg-surface-variant/50'
          "
          title="History"
        >
          <Clock class="w-6 h-6 stroke-[1.5]" :class="currentView === 'transfers' ? 'stroke-2' : ''" />
          <div v-if="currentView === 'transfers'" class="absolute inset-y-2 -left-4 w-1 bg-primary rounded-r-full"></div>
        </button>

        <!-- Settings -->
        <button
          @click="currentView = 'settings'"
          :class="[
            'relative p-3 rounded-xl flex items-center justify-center group transition-colors',
            currentView === 'settings' ? 'bg-primary/10 text-primary' : 'text-on-surface-variant hover:text-on-surface hover:bg-surface-variant/50'
          ]"
          title="Settings"
        >
          <Settings class="w-6 h-6 stroke-[1.5]" :class="currentView === 'settings' ? 'stroke-2' : ''" />
          <div v-if="currentView === 'settings'" class="absolute inset-y-2 -left-4 w-1 bg-primary rounded-r-full"></div>
        </button>
      </div>
    </nav>

    <!-- Main Canvas Content -->
    <main class="flex-1 flex flex-col relative overflow-y-auto">
      <UpdateBanner />
      <div class="flex-1 p-8 flex flex-col items-center">
        
        <template v-if="currentView === 'devices'">
          <!-- Device List -->
          <div class="w-full max-w-[900px] mt-4">
            <DeviceList
              :devices="devices"
              :selected-id="selectedId"
              :is-discovering="isDiscovering"
              @select="handleSelect"
              @pair="handlePair"
              @scan="triggerScan"
            />
          </div>
        </template>

        <template v-else-if="currentView === 'device-details' && selectedDevice">
          <DeviceDetailsView
            :device="selectedDevice"
            @back="currentView = 'devices'; selectedId = null"
            @pair="handlePair"
            @forget="handleForget"
          />
        </template>

        <template v-else-if="currentView === 'transfers'">
          <div class="flex-1 flex flex-col min-h-0 relative z-10 w-full max-w-7xl mx-auto px-6 md:px-12 py-8">
            <h2 class="text-headline-lg font-headline-lg text-on-surface tracking-tight mb-6">History</h2>
            <TransfersView :device-id="null" :device-name="'All History'" />
          </div>
        </template>

        <template v-else-if="currentView === 'settings'">
          <div class="w-full flex justify-center pt-8">
            <SettingsView />
          </div>
        </template>

      </div>

    </main>


    <!-- Modals -->
    <PairingDialog
      v-if="pairingRequest"
      :is-open="pairingRequest.isOpen"
      :device-name="pairingRequest.device.name"
      :busy="pairingBusy"
      @close="handlePairCancel"
      @confirm="handlePairConfirm"
    />

    <FileAcceptDialog
      v-if="fileOffer"
      :is-open="fileOffer.isOpen"
      :transfer-id="fileOffer.transferId"
      :file-name="fileOffer.fileName"
      :file-size="fileOffer.fileSize"
      :sender-name="fileOffer.senderName"
      :is-dir="fileOffer.isDir"
      :file-count="fileOffer.fileCount"
      :subfolder-count="fileOffer.subfolderCount"
      :top-extensions="fileOffer.topExtensions"
      :file-exists="fileOffer.fileExists"
      @close="fileOffer.isOpen = false"
      @accept="handleAcceptFile"
      @reject="handleRejectFile"
    />

    <!-- Sender: show our code until the other user types it -->
    <AppDialog
      :open="!!outgoingPairing"
      :title="`Pair with ${outgoingPairingName}`"
      description="Type this code on the other device. If it matches there, nobody is in between."
      :icon="KeyRound"
      close-on="escape"
      @close="cancelOutgoingPairing"
    >
      <p
        v-if="outgoingPairing"
        class="flex justify-center gap-[0.5em] rounded-2xl border border-surface-container-high bg-surface-container-lowest py-5 font-code-display text-[40px] leading-12 font-semibold tracking-[0.12em] text-primary"
        :aria-label="`Pairing code ${outgoingPairing.code.split('').join(' ')}`"
      >
        <span>{{ outgoingPairing.code.slice(0, 3) }}</span><span>{{ outgoingPairing.code.slice(3) }}</span>
      </p>
      <p class="flex items-center justify-center gap-2.5 text-body-md text-on-surface-variant" role="status">
        <span class="h-2 w-2 animate-pulse rounded-full bg-secondary" aria-hidden="true"></span>
        Waiting for the other device…
      </p>
      <template #actions>
        <AppButton variant="outline" @click="cancelOutgoingPairing">Cancel pairing</AppButton>
      </template>
    </AppDialog>
  </div>
</template>

