<script setup lang="ts">
import { Settings, Monitor, Shield, Palette, FolderOpen, Activity, FolderSync, Loader2, RefreshCw } from 'lucide-vue-next';
import { computed, onMounted, ref } from 'vue';
import SyncSettings from './SyncSettings.vue';
import NetworkDiagnostics from './NetworkDiagnostics.vue';
import AppButton from './AppButton.vue';
import ToggleSwitch from './ToggleSwitch.vue';
import SettingRow from './SettingRow.vue';
import SettingSection from './SettingSection.vue';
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
      
      <SettingSection title="General" :icon="Monitor">
        <SettingRow
          label="Device name"
          description="This is how you will appear to others on the local network."
          stacked
        >
          <template #default="{ id, describedby }">
            <div class="relative">
              <Monitor class="w-5 h-5 absolute left-3 top-1/2 -translate-y-1/2 text-on-surface-variant" aria-hidden="true" />
              <input :id="id" v-model="settings.device_name" :aria-describedby="describedby" @blur="saveSettings" type="text" class="w-full bg-surface-container border border-outline-variant/30 rounded-xl py-3 pl-10 pr-4 text-on-surface focus:border-primary focus:ring-1 focus:ring-primary transition-colors outline-none font-body-md" />
            </div>
          </template>
        </SettingRow>

        <SettingRow label="Download destination" text-only>
          <template #detail>
            <p class="flex min-w-0 items-center gap-2 text-body-sm text-on-surface-variant font-code-display">
              <FolderOpen class="w-4 h-4 shrink-0" aria-hidden="true" />
              <span class="truncate" :title="settings.download_dir">{{ settings.download_dir }}</span>
            </p>
          </template>
          <AppButton variant="surface" @click="changeDownloadDir">Change</AppButton>
        </SettingRow>
      </SettingSection>

      <SettingSection title="Security & Privacy" :icon="Shield" tone="secondary">
        <SettingRow
          label="Discoverable on local network"
          description="Allow unpaired devices on the same Wi-Fi to see this device."
        >
          <template #default="{ id, describedby }">
            <ToggleSwitch :id="id" v-model="settings.is_discoverable" :describedby="describedby" @change="saveSettings" />
          </template>
        </SettingRow>

        <SettingRow
          label="Auto-accept from paired devices"
          description="Files from verified paired devices download without a prompt. Existing files are never overwritten; a numbered copy is saved instead."
        >
          <template #default="{ id, describedby }">
            <ToggleSwitch :id="id" v-model="settings.auto_accept" :describedby="describedby" @change="saveSettings" />
          </template>
        </SettingRow>
      </SettingSection>

      <SettingSection title="Updates" :icon="RefreshCw">
        <SettingRow
          label="Check for updates automatically"
          description="Shortly after starting, then once a day, ProxiShare asks GitHub whether a new version exists. GitHub sees your IP address, but nothing about your files or devices."
        >
          <template #default="{ id, describedby }">
            <ToggleSwitch :id="id" v-model="settings.check_for_updates" :describedby="describedby" @change="saveSettings" />
          </template>
        </SettingRow>

        <SettingRow label="Current version" text-only>
          <template #detail>
            <p class="text-body-sm text-on-surface-variant font-code-display">
              {{ appVersion ? `v${appVersion}` : 'Unknown' }}
            </p>
            <p
              v-if="checkMessage"
              class="text-body-sm mt-1"
              :class="checkStatus === 'error' ? 'text-danger' : checkStatus === 'found' ? 'text-primary' : 'text-on-surface-variant'"
              :title="checkStatus === 'error' ? checkError?.message : undefined"
              aria-live="polite"
            >
              {{ checkMessage }}
            </p>
          </template>
          <AppButton variant="surface" :disabled="checkStatus === 'checking'" @click="checkNow">
            <Loader2 v-if="checkStatus === 'checking'" class="w-4 h-4 animate-spin" aria-hidden="true" />
            <RefreshCw v-else class="w-4 h-4" aria-hidden="true" />
            {{ checkStatus === 'checking' ? 'Checking…' : 'Check now' }}
          </AppButton>
        </SettingRow>
      </SettingSection>

      <SettingSection title="Folder Sync" :icon="FolderSync" tone="success">
        <SyncSettings />
      </SettingSection>

      <SettingSection title="Appearance" :icon="Palette" tone="tertiary">
        <div>
          <p id="theme-label" class="text-body-md font-medium text-on-surface mb-4">Theme</p>
          <div role="group" aria-labelledby="theme-label" class="grid grid-cols-3 gap-3 sm:gap-4">
            <!-- Light -->
            <button type="button" :aria-pressed="settings.theme === 'light'" @click="updateSettings({ theme: 'light' })" :class="['flex flex-col items-center gap-3 p-4 rounded-xl border transition-all', settings.theme === 'light' ? 'border-primary bg-primary/10 text-primary' : 'border-white/5 hover:border-primary/50 hover:bg-white/5 text-on-surface-variant hover:text-on-surface']">
              <div class="w-full aspect-[4/3] bg-[#f4f4f5] rounded-lg border border-[#e4e4e7] flex flex-col gap-1 p-2 shadow-sm">
                <div class="w-full h-2 bg-[#e4e4e7] rounded-sm"></div>
                <div class="w-2/3 h-2 bg-[#d4d4d8] rounded-sm"></div>
              </div>
              <span class="text-sm font-medium">Light</span>
            </button>
            
            <!-- Dark -->
            <button type="button" :aria-pressed="settings.theme === 'dark'" @click="updateSettings({ theme: 'dark' })" :class="['flex flex-col items-center gap-3 p-4 rounded-xl border transition-all', settings.theme === 'dark' ? 'border-primary bg-primary/10 text-primary' : 'border-white/5 hover:border-primary/50 hover:bg-white/5 text-on-surface-variant hover:text-on-surface']">
              <div class="w-full aspect-[4/3] bg-surface-container rounded-lg border border-outline-variant/30 flex flex-col gap-1 p-2 shadow-sm">
                <div class="w-full h-2 bg-surface-bright rounded-sm"></div>
                <div class="w-2/3 h-2 bg-primary/50 rounded-sm"></div>
              </div>
              <span class="text-sm font-medium">Dark</span>
            </button>
            
            <!-- System -->
            <button type="button" :aria-pressed="settings.theme === 'system'" @click="updateSettings({ theme: 'system' })" :class="['flex flex-col items-center gap-3 p-4 rounded-xl border transition-all', settings.theme === 'system' ? 'border-primary bg-primary/10 text-primary' : 'border-white/5 hover:border-primary/50 hover:bg-white/5 text-on-surface-variant hover:text-on-surface']">
              <div class="w-full aspect-[4/3] rounded-lg border border-outline-variant/30 flex overflow-hidden shadow-sm">
                <div class="w-1/2 h-full bg-[#f4f4f5] border-r border-outline-variant/30"></div>
                <div class="w-1/2 h-full bg-surface-container"></div>
              </div>
              <span class="text-sm font-medium">System</span>
            </button>
          </div>
        </div>
      </SettingSection>

      <SettingSection title="Diagnostics" :icon="Activity" tone="neutral" class="mb-8">
        <NetworkDiagnostics />
      </SettingSection>

    </div>
  </div>
</template>
