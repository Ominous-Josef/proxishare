<script setup lang="ts">
import { Settings, Monitor, Shield, Palette, FolderOpen, Activity, FolderSync, Loader2, RefreshCw } from 'lucide-vue-next';
import { computed, onMounted, ref } from 'vue';
import SyncSettings from './SyncSettings.vue';
import NetworkDiagnostics from './NetworkDiagnostics.vue';
import AppButton from './AppButton.vue';
import ToggleSwitch from './ToggleSwitch.vue';
import { useSettings } from '../composables/useSettings';
import { useUpdates } from '../composables/useUpdates';
import { open } from '@tauri-apps/plugin-dialog';
import { getVersion } from '@tauri-apps/api/app';

const { settings, isLoading, loadSettings, saveSettings, updateSettings } = useSettings();
const { available, checkStatus, checkError, checkNow } = useUpdates();

const appVersion = ref<string | null>(null);

onMounted(() => {
  loadSettings();
  getVersion()
    .then((version) => (appVersion.value = version))
    .catch((e: unknown) => console.error('[Settings] Could not read app version:', e));
});

/** One line under "Check now" describing the last manual check. */
const checkMessage = computed<string | null>(() => {
  switch (checkStatus.value) {
    case 'checking':
      return 'Checking…';
    case 'up_to_date':
      return "You're on the latest version.";
    case 'found':
      return available.value ? `Version ${available.value.version} is available.` : null;
    case 'error':
      return checkError.value?.kind === 'offline'
        ? "Couldn't reach GitHub. Check your internet connection."
        : "Couldn't check for updates right now. Try again later.";
    default:
      return null;
  }
});

const changeDownloadDir = async () => {
  const selected = await open({
    directory: true,
    multiple: false,
    defaultPath: settings.value.download_dir,
  });
  if (selected && !Array.isArray(selected)) {
    updateSettings({ download_dir: selected });
  }
};

</script>

<template>
  <div class="w-full max-w-4xl flex flex-col items-center p-4">
    
    <header class="w-full flex items-center justify-between mb-8">
      <div>
        <h2 class="text-headline-lg font-headline-lg text-primary-fixed tracking-tight">Settings</h2>
        <p class="text-body-md font-body-md text-on-surface-variant mt-1">Manage your local sharing preferences and security.</p>
      </div>
      <div class="w-12 h-12 rounded-2xl bg-primary/10 flex items-center justify-center border border-primary/20">
        <Settings class="w-6 h-6 text-primary" />
      </div>
    </header>

    <div v-if="isLoading" class="w-full flex justify-center py-24">
      <Loader2 class="w-8 h-8 animate-spin text-primary/50" />
    </div>

    <div v-else class="w-full flex flex-col gap-8">
      
      <!-- General Section -->
      <section class="bg-surface-container-high border border-white/5 rounded-2xl p-6 shadow-lg">
        <h3 class="text-label-caps font-label-caps text-primary uppercase mb-6 flex items-center gap-2 tracking-widest">
          <Monitor class="w-4 h-4" /> General
        </h3>
        
        <div class="flex flex-col gap-6">
          <div class="flex flex-col gap-2">
            <label class="text-body-md font-medium text-on-surface">Device Name</label>
            <p class="text-body-sm text-on-surface-variant mb-1">This is how you will appear to others on the local network.</p>
            <div class="relative">
              <Monitor class="w-5 h-5 absolute left-3 top-1/2 -translate-y-1/2 text-on-surface-variant" />
              <input v-model="settings.device_name" @blur="saveSettings" type="text" class="w-full bg-surface-container border border-outline-variant/30 rounded-xl py-3 pl-10 pr-4 text-on-surface focus:border-primary focus:ring-1 focus:ring-primary transition-colors outline-none font-body-md" />
            </div>
          </div>
          
          <div class="h-px w-full bg-white/5"></div>
          
          <div class="flex flex-col gap-2">
            <label class="text-body-md font-medium text-on-surface">Download Destination</label>
            <div class="flex items-center gap-3">
              <div class="flex-1 bg-surface-container border border-outline-variant/30 rounded-xl py-3 px-4 text-on-surface-variant font-code-display text-[13px] flex items-center gap-2 overflow-hidden">
                <FolderOpen class="w-4 h-4 shrink-0" />
                <span class="truncate">{{ settings.download_dir }}</span>
              </div>
              <AppButton variant="surface" @click="changeDownloadDir">
                Change
              </AppButton>
            </div>
          </div>
        </div>
      </section>

      <!-- Security Section -->
      <section class="bg-surface-container-high border border-white/5 rounded-2xl p-6 shadow-lg">
        <h3 class="text-label-caps font-label-caps text-secondary uppercase mb-6 flex items-center gap-2 tracking-widest">
          <Shield class="w-4 h-4" /> Security & Privacy
        </h3>
        
        <div class="flex flex-col gap-6">
          <div class="flex items-center justify-between gap-4">
            <div>
              <label class="text-body-md font-medium text-on-surface block">Discoverable on Local Network</label>
              <p class="text-body-sm text-on-surface-variant mt-1">Allow unpaired devices on the same Wi-Fi to see this device.</p>
            </div>
            <ToggleSwitch v-model="settings.is_discoverable" label="Discoverable on local network" @change="saveSettings" />
          </div>
          
          <div class="h-px w-full bg-white/5"></div>
          
          <div class="flex items-center justify-between gap-4">
            <div>
              <label class="text-body-md font-medium text-on-surface block">Auto-accept from Paired Devices</label>
              <p class="text-body-sm text-on-surface-variant mt-1">Files from verified paired devices download without a prompt. Existing files are never overwritten; a numbered copy is saved instead.</p>
            </div>
            <ToggleSwitch v-model="settings.auto_accept" label="Auto-accept from paired devices" @change="saveSettings" />
          </div>
        </div>
      </section>

      <!-- Updates Section -->
      <section class="bg-surface-container-high border border-white/5 rounded-2xl p-6 shadow-lg">
        <h3 class="text-label-caps font-label-caps text-primary uppercase mb-6 flex items-center gap-2 tracking-widest">
          <RefreshCw class="w-4 h-4" /> Updates
        </h3>

        <div class="flex flex-col gap-6">
          <div class="flex items-center justify-between gap-4">
            <div>
              <label class="text-body-md font-medium text-on-surface block">Check for Updates Automatically</label>
              <p class="text-body-sm text-on-surface-variant mt-1">
                Shortly after starting, then once a day, ProxiShare asks GitHub whether a new version exists.
                GitHub sees your IP address, but nothing about your files or devices.
              </p>
            </div>
            <ToggleSwitch v-model="settings.check_for_updates" label="Check for updates automatically" @change="saveSettings" />
          </div>

          <div class="h-px w-full bg-white/5"></div>

          <div class="flex flex-wrap items-center justify-between gap-4">
            <div class="min-w-0">
              <label class="text-body-md font-medium text-on-surface block">Current Version</label>
              <p class="text-body-sm text-on-surface-variant mt-1 font-code-display">
                {{ appVersion ? `v${appVersion}` : 'Unknown' }}
              </p>
              <p
                v-if="checkMessage"
                class="text-body-sm mt-2 truncate"
                :class="checkStatus === 'error' ? 'text-danger' : checkStatus === 'found' ? 'text-primary' : 'text-on-surface-variant'"
                :title="checkStatus === 'error' ? checkError?.message : checkMessage"
                aria-live="polite"
              >
                {{ checkMessage }}
              </p>
            </div>
            <AppButton variant="surface" :disabled="checkStatus === 'checking'" @click="checkNow">
              <Loader2 v-if="checkStatus === 'checking'" class="w-4 h-4 animate-spin" />
              <RefreshCw v-else class="w-4 h-4" />
              {{ checkStatus === 'checking' ? 'Checking…' : 'Check now' }}
            </AppButton>
          </div>
        </div>
      </section>

      <!-- Auto Sync Section -->
      <section class="bg-surface-container-high border border-white/5 rounded-2xl p-6 shadow-lg">
        <h3 class="text-label-caps font-label-caps text-success uppercase mb-6 flex items-center gap-2 tracking-widest">
          <FolderSync class="w-4 h-4" /> Folder Sync
        </h3>
        <SyncSettings />
      </section>

      <!-- Appearance Section -->
      <section class="bg-surface-container-high border border-white/5 rounded-2xl p-6 shadow-lg">
        <h3 class="text-label-caps font-label-caps text-tertiary-fixed uppercase mb-6 flex items-center gap-2 tracking-widest">
          <Palette class="w-4 h-4" /> Appearance
        </h3>
        
        <div>
          <label class="text-body-md font-medium text-on-surface block mb-4">Theme Preference</label>
          <div class="grid grid-cols-3 gap-4">
            <!-- Light -->
            <button @click="updateSettings({ theme: 'light' })" :class="['flex flex-col items-center gap-3 p-4 rounded-xl border transition-all', settings.theme === 'light' ? 'border-primary bg-primary/10 text-primary' : 'border-white/5 hover:border-primary/50 hover:bg-white/5 text-on-surface-variant hover:text-on-surface']">
              <div class="w-full aspect-[4/3] bg-[#f4f4f5] rounded-lg border border-[#e4e4e7] flex flex-col gap-1 p-2 shadow-sm">
                <div class="w-full h-2 bg-[#e4e4e7] rounded-sm"></div>
                <div class="w-2/3 h-2 bg-[#d4d4d8] rounded-sm"></div>
              </div>
              <span class="text-sm font-medium">Light</span>
            </button>
            
            <!-- Dark -->
            <button @click="updateSettings({ theme: 'dark' })" :class="['flex flex-col items-center gap-3 p-4 rounded-xl border transition-all', settings.theme === 'dark' ? 'border-primary bg-primary/10 text-primary' : 'border-white/5 hover:border-primary/50 hover:bg-white/5 text-on-surface-variant hover:text-on-surface']">
              <div class="w-full aspect-[4/3] bg-surface-container rounded-lg border border-outline-variant/30 flex flex-col gap-1 p-2 shadow-sm">
                <div class="w-full h-2 bg-surface-bright rounded-sm"></div>
                <div class="w-2/3 h-2 bg-primary/50 rounded-sm"></div>
              </div>
              <span class="text-sm font-medium">Dark</span>
            </button>
            
            <!-- System -->
            <button @click="updateSettings({ theme: 'system' })" :class="['flex flex-col items-center gap-3 p-4 rounded-xl border transition-all', settings.theme === 'system' ? 'border-primary bg-primary/10 text-primary' : 'border-white/5 hover:border-primary/50 hover:bg-white/5 text-on-surface-variant hover:text-on-surface']">
              <div class="w-full aspect-[4/3] rounded-lg border border-outline-variant/30 flex overflow-hidden shadow-sm">
                <div class="w-1/2 h-full bg-[#f4f4f5] border-r border-outline-variant/30"></div>
                <div class="w-1/2 h-full bg-surface-container"></div>
              </div>
              <span class="text-sm font-medium">System</span>
            </button>
          </div>
        </div>
      </section>

      <!-- Network Diagnostics Section -->
      <section class="bg-surface-container-high border border-white/5 rounded-2xl p-6 shadow-lg mb-8">
        <h3 class="text-label-caps font-label-caps text-on-surface-variant uppercase mb-6 flex items-center gap-2 tracking-widest">
          <Activity class="w-4 h-4" /> Diagnostics
        </h3>
        <NetworkDiagnostics />
      </section>

    </div>
  </div>
</template>
