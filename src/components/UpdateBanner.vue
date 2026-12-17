<script setup lang="ts">
import { computed } from "vue";
import { AlertCircle, Clock, Download, ExternalLink, Loader2, RefreshCw, ShieldAlert } from "lucide-vue-next";
import AppButton from "./AppButton.vue";
import { useUpdates } from "../composables/useUpdates";

const {
  available,
  installPhase,
  installError,
  progressPercent,
  showBanner,
  install,
  dismiss,
  openReleasePage,
} = useUpdates();

/** Which layout to show. */
type View = "available" | "notify" | "downloading" | "installing" | "busy" | "unverified" | "failed";

const view = computed<View>(() => {
  switch (installPhase.value) {
    case "downloading":
      return "downloading";
    case "installing":
      return "installing";
    case "error": {
      const kind = installError.value?.kind;
      if (kind === "verification_failed") return "unverified";
      if (kind === "transfers_active") return "busy";
      return "failed";
    }
    default:
      return available.value?.canInstall ? "available" : "notify";
  }
});

const tone = computed(() => {
  switch (view.value) {
    case "unverified":
      return "bg-warning/10 border-warning/40 text-warning";
    case "failed":
      return "bg-danger/10 border-danger/40 text-danger";
    default:
      return "bg-primary/10 border-primary/20 text-primary";
  }
});

const working = computed(() => view.value === "downloading" || view.value === "installing");
</script>

<template>
  <Transition name="banner">
    <div
      v-if="showBanner && available"
      role="status"
      aria-live="polite"
      class="sticky top-0 z-20 w-full border-b backdrop-blur-md"
      :class="tone"
    >
      <div class="max-w-[900px] mx-auto px-6 py-3 flex flex-wrap items-center gap-x-4 gap-y-2">
        <!-- Icon -->
        <Loader2 v-if="working" class="w-5 h-5 shrink-0 animate-spin" />
        <ShieldAlert v-else-if="view === 'unverified'" class="w-5 h-5 shrink-0" />
        <AlertCircle v-else-if="view === 'failed'" class="w-5 h-5 shrink-0" />
        <Clock v-else-if="view === 'busy'" class="w-5 h-5 shrink-0" />
        <Download v-else class="w-5 h-5 shrink-0" />

        <!-- Message -->
        <div class="flex-1 min-w-[200px] text-on-surface">
          <template v-if="view === 'downloading'">
            <p class="text-body-sm font-medium">
              Downloading ProxiShare {{ available.version }}<span v-if="progressPercent !== null"> · {{ progressPercent }}%</span>
            </p>
            <div class="mt-2 h-1.5 w-full rounded-full bg-surface-variant/60 overflow-hidden">
              <div
                v-if="progressPercent !== null"
                class="h-full rounded-full bg-primary transition-[width] duration-300"
                :style="{ width: `${progressPercent}%` }"
              ></div>
              <div v-else class="h-full w-1/3 rounded-full bg-primary animate-pulse"></div>
            </div>
          </template>

          <p v-else-if="view === 'installing'" class="text-body-sm font-medium">
            Installing ProxiShare {{ available.version }}. It will restart in a moment.
          </p>

          <template v-else-if="view === 'unverified'">
            <p class="text-body-sm font-semibold text-warning">This update couldn't be verified and was not installed.</p>
            <p class="text-body-sm text-on-surface-variant">
              The download didn't match ProxiShare's signature. Download the new version from the release page instead.
            </p>
          </template>

          <template v-else-if="view === 'failed'">
            <p class="text-body-sm font-semibold text-danger">Update failed</p>
            <p class="text-body-sm text-on-surface-variant truncate" :title="installError?.message">
              {{ installError?.message }}
            </p>
          </template>

          <template v-else-if="view === 'busy'">
            <p class="text-body-sm font-medium">ProxiShare {{ available.version }} is ready to install.</p>
            <p class="text-body-sm text-on-surface-variant">Finish or cancel your transfers, then try again.</p>
          </template>

          <template v-else>
            <p class="text-body-sm font-medium truncate" :title="`ProxiShare ${available.version} is available`">
              ProxiShare {{ available.version }} is available
              <span class="text-on-surface-variant font-normal">(you have {{ available.currentVersion }})</span>
            </p>
            <p v-if="view === 'notify'" class="text-body-sm text-on-surface-variant">
              This installation updates through a new download.
            </p>
          </template>
        </div>

        <!-- Actions -->
        <div v-if="!working" class="flex flex-wrap items-center gap-2">
          <template v-if="view === 'available'">
            <AppButton size="xs" @click="install"><Download class="w-4 h-4" /> Install and restart</AppButton>
            <AppButton size="xs" variant="ghost" @click="openReleasePage">What's new</AppButton>
          </template>

          <AppButton v-else-if="view === 'notify'" size="xs" @click="openReleasePage">
            <ExternalLink class="w-4 h-4" /> Download
          </AppButton>

          <template v-else-if="view === 'busy' || view === 'failed'">
            <AppButton size="xs" @click="install"><RefreshCw class="w-4 h-4" /> Try again</AppButton>
            <AppButton size="xs" variant="ghost" @click="openReleasePage">Download manually</AppButton>
          </template>

          <AppButton v-else-if="view === 'unverified'" size="xs" variant="surface" @click="openReleasePage">
            <ExternalLink class="w-4 h-4" /> Release page
          </AppButton>

          <AppButton size="xs" variant="ghost" @click="dismiss">Later</AppButton>
        </div>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.banner-enter-active,
.banner-leave-active {
  transition: all 0.3s cubic-bezier(0.2, 0.8, 0.2, 1);
}
.banner-enter-from,
.banner-leave-to {
  opacity: 0;
  transform: translateY(-100%);
}
</style>
