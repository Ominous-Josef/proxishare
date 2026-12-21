//! Checking for and installing new versions.
//!
//! Each check fetches one signed manifest (`latest.json`) from the project's
//! GitHub releases. Installing downloads the update bundle and only runs it if
//! its signature matches the public key built into this app (and, with
//! `requireSignedVersion`, the version it was signed for). This runs on the
//! Rust side so the rules, such as never installing during a transfer, can't
//! be skipped by the UI.

use crate::AppState;
#[cfg(desktop)]
use crate::TransferStatus;
use serde::Serialize;
#[cfg(desktop)]
use std::collections::HashMap;
#[cfg(desktop)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};
#[cfg(desktop)]
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Mutex;

/// Let startup (discovery, the listener) settle before the first check.
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(30);
/// Time between automatic checks, measured on the wall clock.
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// How often the background task looks at the clock. Monotonic timers stop
/// while a laptop sleeps, so one 24-hour sleep could take days to fire.
const CLOCK_POLL: Duration = Duration::from_secs(60 * 60);
/// Minimum bytes between progress events, so the UI isn't flooded.
#[cfg(desktop)]
const PROGRESS_STEP: u64 = 256 * 1024;
#[cfg(desktop)]
const RELEASE_PAGE: &str = "https://github.com/Ominous-Josef/proxishare/releases/tag/v";

/// A newer version, as the UI sees it.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    /// False when this install can't replace itself (a .deb/.rpm or a dev
    /// build): the UI offers the release page instead.
    pub can_install: bool,
    pub release_url: String,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateErrorKind {
    /// No network, or GitHub unreachable. Automatic checks stay silent.
    Offline,
    /// The manifest was reachable but unusable (e.g. no build for this platform).
    CheckFailed,
    DownloadFailed,
    /// The download's signature or signed version didn't match. Never retried
    /// automatically: it can mean the download was tampered with.
    VerificationFailed,
    InstallFailed,
    /// A transfer is pending, running or paused.
    TransfersActive,
    AlreadyInstalling,
    /// Nothing found by the last check.
    NothingToInstall,
    /// This install can't update itself.
    Unsupported,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateError {
    pub kind: UpdateErrorKind,
    pub message: String,
}

impl UpdateError {
    fn new(kind: UpdateErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

#[cfg(desktop)]
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct UpdateProgress {
    downloaded: u64,
    total: Option<u64>,
}

#[derive(Default)]
pub struct UpdateState {
    /// The last update found, ready to install.
    #[cfg(desktop)]
    pending: Mutex<Option<tauri_plugin_updater::Update>>,
    info: Mutex<Option<UpdateInfo>>,
    #[cfg(desktop)]
    installing: AtomicBool,
}

/// Whether this kind of install can replace itself in place.
///
/// .deb and .rpm can technically be updated by the plugin (it asks for an
/// admin password through pkexec), but for now they get a notice pointing to
/// the release page instead. `None` is a dev build (`tauri dev`), which must
/// never try to install a release over itself.
#[cfg(desktop)]
fn can_self_update(bundle: Option<BundleType>) -> bool {
    matches!(
        bundle,
        Some(BundleType::AppImage | BundleType::Msi | BundleType::Nsis | BundleType::App)
    )
}

/// A transfer that an update would interrupt.
#[cfg(desktop)]
fn transfers_active(transfers: &HashMap<String, TransferStatus>) -> bool {
    transfers.values().any(|status| {
        matches!(
            status,
            TransferStatus::Pending | TransferStatus::InProgress | TransferStatus::Paused
        )
    })
}

#[cfg(desktop)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Check,
    Download,
    Install,
}

#[cfg(desktop)]
fn classify(phase: Phase, error: &tauri_plugin_updater::Error) -> UpdateErrorKind {
    use tauri_plugin_updater::Error as E;
    match error {
        E::Minisign(_)
        | E::Base64(_)
        | E::SignatureUtf8(_)
        | E::SignedVersionMismatch { .. }
        | E::MissingSignedVersion => UpdateErrorKind::VerificationFailed,
        // ReleaseNotFound means the server answered without a usable manifest
        // (e.g. a release published without update files): not "offline".
        E::Reqwest(_) | E::Network(_) | E::Http(_) => match phase {
            Phase::Check => UpdateErrorKind::Offline,
            _ => UpdateErrorKind::DownloadFailed,
        },
        _ => match phase {
            Phase::Check => UpdateErrorKind::CheckFailed,
            Phase::Download => UpdateErrorKind::DownloadFailed,
            Phase::Install => UpdateErrorKind::InstallFailed,
        },
    }
}

#[cfg(desktop)]
fn plugin_error(phase: Phase, error: tauri_plugin_updater::Error) -> UpdateError {
    UpdateError::new(classify(phase, &error), error.to_string())
}

/// Asks the release server for a newer version and remembers the answer.
#[cfg(desktop)]
async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, UpdateError> {
    use tauri_plugin_updater::UpdaterExt;

    let updater = app.updater().map_err(|e| plugin_error(Phase::Check, e))?;
    let found = updater.check().await.map_err(|e| plugin_error(Phase::Check, e))?;
    let info = found.as_ref().map(|update| UpdateInfo {
        version: update.version.clone(),
        current_version: update.current_version.clone(),
        can_install: can_self_update(tauri::utils::platform::bundle_type()),
        release_url: format!("{}{}", RELEASE_PAGE, update.version),
    });

    let state = app.state::<UpdateState>();
    *state.pending.lock().await = found;
    *state.info.lock().await = info.clone();
    Ok(info)
}

#[cfg(not(desktop))]
async fn check(_app: &AppHandle) -> Result<Option<UpdateInfo>, UpdateError> {
    Ok(None)
}

/// Checks once after startup, then every `CHECK_INTERVAL`, while the
/// "check for updates" setting is on. Results go to the UI as
/// `update-available` events; failures are only logged.
pub fn spawn_periodic_checks(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK_DELAY).await;
        let mut last_check: Option<SystemTime> = None;
        loop {
            let due = last_check
                .and_then(|t| t.elapsed().ok())
                .is_none_or(|elapsed| elapsed >= CHECK_INTERVAL);
            let enabled = app
                .state::<AppState>()
                .settings
                .read()
                .await
                .get_settings()
                .check_for_updates;
            if due && enabled {
                last_check = Some(SystemTime::now());
                match check(&app).await {
                    Ok(Some(info)) => {
                        println!("[Updates] Version {} is available", info.version);
                        let _ = app.emit("update-available", info);
                    }
                    Ok(None) => println!("[Updates] Up to date"),
                    Err(e) => println!("[Updates] Check failed ({:?}): {}", e.kind, e.message),
                }
            }
            tokio::time::sleep(CLOCK_POLL).await;
        }
    });
}

/// A manual check ("Check now"). Works even with automatic checks turned off.
#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> Result<Option<UpdateInfo>, UpdateError> {
    check(&app).await
}

/// The update found by the last check, if any (e.g. for a UI that just loaded).
#[tauri::command]
pub async fn get_pending_update(updates: State<'_, UpdateState>) -> Result<Option<UpdateInfo>, UpdateError> {
    Ok(updates.info.lock().await.clone())
}

/// Downloads, verifies and installs the update found by the last check, then
/// restarts. Refuses while a transfer could be interrupted.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    state: State<'_, AppState>,
    updates: State<'_, UpdateState>,
) -> Result<(), UpdateError> {
    #[cfg(not(desktop))]
    {
        let _ = (app, state, updates);
        Err(UpdateError::new(UpdateErrorKind::Unsupported, "Updates aren't supported here"))
    }

    #[cfg(desktop)]
    {
        if !can_self_update(tauri::utils::platform::bundle_type()) {
            return Err(UpdateError::new(
                UpdateErrorKind::Unsupported,
                "This installation can't update itself. Download the new version instead.",
            ));
        }
        let busy = || async { transfers_active(&*state.transfers.read().await) };
        if busy().await {
            return Err(UpdateError::new(
                UpdateErrorKind::TransfersActive,
                "Finish or cancel your transfers before updating.",
            ));
        }
        let update = updates.pending.lock().await.clone().ok_or_else(|| {
            UpdateError::new(UpdateErrorKind::NothingToInstall, "No update to install")
        })?;
        if updates.installing.swap(true, Ordering::SeqCst) {
            return Err(UpdateError::new(
                UpdateErrorKind::AlreadyInstalling,
                "An update is already being installed",
            ));
        }

        let result = async {
            let mut downloaded = 0u64;
            let mut last_emitted = 0u64;
            let bytes = update
                .download(
                    |chunk, total| {
                        downloaded += chunk as u64;
                        if downloaded - last_emitted >= PROGRESS_STEP || Some(downloaded) == total {
                            last_emitted = downloaded;
                            let _ = app.emit("update-progress", UpdateProgress { downloaded, total });
                        }
                    },
                    || {},
                )
                .await
                .map_err(|e| plugin_error(Phase::Download, e))?;

            // A transfer may have started while we were downloading.
            if busy().await {
                return Err(UpdateError::new(
                    UpdateErrorKind::TransfersActive,
                    "A transfer started during the download. Install again once it finishes.",
                ));
            }
            update.install(bytes).map_err(|e| plugin_error(Phase::Install, e))
        }
        .await;

        updates.installing.store(false, Ordering::SeqCst);
        result?;
        // On Windows the installer has already closed the app; elsewhere,
        // restart into the new version.
        app.restart()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(desktop)]
    #[test]
    fn only_self_contained_installs_update_themselves() {
        assert!(can_self_update(Some(BundleType::AppImage)));
        assert!(can_self_update(Some(BundleType::Msi)));
        assert!(can_self_update(Some(BundleType::Nsis)));
        assert!(can_self_update(Some(BundleType::App)));
        assert!(!can_self_update(Some(BundleType::Deb)));
        assert!(!can_self_update(Some(BundleType::Rpm)));
        // A dev build must never install a release over itself.
        assert!(!can_self_update(None));
    }

    #[cfg(desktop)]
    #[test]
    fn unfinished_transfers_block_installing() {
        let mut transfers = HashMap::new();
        transfers.insert("a".to_string(), TransferStatus::Completed);
        transfers.insert("b".to_string(), TransferStatus::Failed);
        assert!(!transfers_active(&transfers));
        for status in [TransferStatus::Pending, TransferStatus::InProgress, TransferStatus::Paused] {
            transfers.insert("c".to_string(), status);
            assert!(transfers_active(&transfers), "{:?} should block", status);
        }
    }

    #[cfg(desktop)]
    #[test]
    fn errors_are_told_apart() {
        use tauri_plugin_updater::Error as E;
        // Bad signatures are a security failure, whenever they happen.
        assert_eq!(classify(Phase::Download, &E::MissingSignedVersion), UpdateErrorKind::VerificationFailed);
        assert_eq!(
            classify(Phase::Download, &E::SignatureUtf8("x".into())),
            UpdateErrorKind::VerificationFailed
        );
        assert_eq!(
            classify(
                Phase::Download,
                &E::SignedVersionMismatch {
                    signed: "1.3.0".into(),
                    announced: "1.4.0".into()
                }
            ),
            UpdateErrorKind::VerificationFailed
        );
        // Network trouble while checking is "offline"; while downloading it's a failed download.
        assert_eq!(classify(Phase::Check, &E::Network("down".into())), UpdateErrorKind::Offline);
        assert_eq!(classify(Phase::Check, &E::ReleaseNotFound), UpdateErrorKind::CheckFailed);
        assert_eq!(classify(Phase::Download, &E::Network("down".into())), UpdateErrorKind::DownloadFailed);
        // Anything else is attributed to the phase it happened in.
        assert_eq!(classify(Phase::Check, &E::TargetsNotFound(vec![])), UpdateErrorKind::CheckFailed);
        assert_eq!(classify(Phase::Install, &E::DebInstallFailed), UpdateErrorKind::InstallFailed);
    }
}
