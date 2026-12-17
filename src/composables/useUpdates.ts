import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { computed, ref } from "vue";
import { useToast } from "./useToast";

// These mirror the types in src-tauri/src/updates.rs; keep them in step.

export interface UpdateInfo {
  version: string;
  currentVersion: string;
  /** False for .deb/.rpm and dev builds: offer the release page instead. */
  canInstall: boolean;
  releaseUrl: string;
}

const UPDATE_ERROR_KINDS = [
  "offline",
  "check_failed",
  "download_failed",
  "verification_failed",
  "install_failed",
  "transfers_active",
  "already_installing",
  "nothing_to_install",
  "unsupported",
] as const;

export type UpdateErrorKind = (typeof UPDATE_ERROR_KINDS)[number];

export interface UpdateError {
  kind: UpdateErrorKind;
  message: string;
}

interface UpdateProgress {
  downloaded: number;
  total: number | null;
}

/** Where an install is. */
export type InstallPhase = "idle" | "downloading" | "installing" | "error";
/** Result of the last manual check. */
export type CheckStatus = "idle" | "checking" | "up_to_date" | "found" | "error";

const LATEST_RELEASE_PAGE = "https://github.com/Ominous-Josef/proxishare/releases/latest";

// Shared by every component that uses updates.
const available = ref<UpdateInfo | null>(null);
const dismissed = ref(false);
const installPhase = ref<InstallPhase>("idle");
const installError = ref<UpdateError | null>(null);
const progress = ref<UpdateProgress | null>(null);
const checkStatus = ref<CheckStatus>("idle");
const checkError = ref<UpdateError | null>(null);
let listening: Promise<UnlistenFn[]> | null = null;

function isUpdateError(value: unknown): value is UpdateError {
  if (typeof value !== "object" || value === null) return false;
  const { kind, message } = value as Record<string, unknown>;
  return (
    typeof message === "string" &&
    typeof kind === "string" &&
    (UPDATE_ERROR_KINDS as readonly string[]).includes(kind)
  );
}

/** Commands reject with an `UpdateError`; anything else gets `fallback`. */
function toUpdateError(error: unknown, fallback: UpdateErrorKind): UpdateError {
  return isUpdateError(error) ? error : { kind: fallback, message: String(error) };
}

function setAvailable(info: UpdateInfo) {
  // "Later" hides one version; a newer one shows again.
  if (available.value?.version !== info.version) {
    dismissed.value = false;
  }
  available.value = info;
}

export function useUpdates() {
  const { addToast } = useToast();

  /** Starts listening for backend events. Safe to call more than once. */
  const init = () => {
    if (!listening) {
      listening = Promise.all([
        listen<UpdateInfo>("update-available", (event) => setAvailable(event.payload)),
        listen<UpdateProgress>("update-progress", (event) => {
          progress.value = event.payload;
          const { downloaded, total } = event.payload;
          if (total !== null && downloaded >= total) {
            installPhase.value = "installing";
          }
        }),
      ]);
      // A check may have finished before this page loaded.
      invoke<UpdateInfo | null>("get_pending_update")
        .then((info) => {
          if (info) setAvailable(info);
        })
        .catch((e: unknown) => console.error("[Updates] Could not read pending update:", e));
    }
    return listening;
  };

  const checkNow = async () => {
    if (checkStatus.value === "checking") return;
    checkStatus.value = "checking";
    checkError.value = null;
    try {
      const info = await invoke<UpdateInfo | null>("check_for_updates");
      if (info) {
        setAvailable(info);
        dismissed.value = false;
        checkStatus.value = "found";
      } else {
        available.value = null;
        checkStatus.value = "up_to_date";
      }
    } catch (e: unknown) {
      checkError.value = toUpdateError(e, "check_failed");
      checkStatus.value = "error";
    }
  };

  const install = async () => {
    if (installPhase.value === "downloading" || installPhase.value === "installing") return;
    installError.value = null;
    progress.value = null;
    installPhase.value = "downloading";
    try {
      await invoke("install_update");
      // The app restarts from here; this only shows if that takes a moment.
      installPhase.value = "installing";
    } catch (e: unknown) {
      installError.value = toUpdateError(e, "install_failed");
      installPhase.value = "error";
    }
  };

  /** Hides the banner until a newer version or the next launch. */
  const dismiss = () => {
    dismissed.value = true;
    if (installPhase.value === "error") {
      installPhase.value = "idle";
      installError.value = null;
    }
  };

  const openReleasePage = async () => {
    try {
      await openUrl(available.value?.releaseUrl ?? LATEST_RELEASE_PAGE);
    } catch (e: unknown) {
      addToast("Couldn't open the release page: " + String(e), "error");
    }
  };

  return {
    available,
    installPhase,
    installError,
    checkStatus,
    checkError,
    showBanner: computed(() => available.value !== null && !dismissed.value),
    /** Download progress 0–100, or null while the size is unknown. */
    progressPercent: computed<number | null>(() => {
      const p = progress.value;
      if (!p || !p.total) return null;
      return Math.min(100, Math.round((p.downloaded / p.total) * 100));
    }),
    init,
    checkNow,
    install,
    dismiss,
    openReleasePage,
  };
}
