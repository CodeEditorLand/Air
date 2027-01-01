//! # LibraryAir::Updates::Manager::UpdateManager: update lifecycle authority
//!
//! ## Contract
//!
//! - `new(AppState) -> Result<Self>`: expands and creates the cache, staging
//!   and backup directories, loads rollback history (default `max_versions =
//!   5`), initialises `UpdateStatus` and marks the `updates` service running.
//! - `CheckForUpdates() -> Result<Option<UpdateInfo>>`: returns `Ok(None)` when
//!   updates are disabled; fetches the server manifest using the live
//!   `Updates.Channel`, rejects versions not newer than the running build or
//!   below `min_compatible_version`, updates status, records telemetry and
//!   auto-downloads when configured.
//! - `DownloadUpdate(&UpdateInfo) -> Result<()>`: validates disk space for
//!   twice the package size, reuses an incomplete matching `DownloadSession`
//!   (or starts a new one), resumes a partial temp file with a `Range` header,
//!   streams chunks, verifies the primary SHA-256 checksum, every additional
//!   checksum (the `md5`/`sha512`/`crc32` entries exist only for upstream feed
//!   compatibility; MD5 is never the sole integrity gate), and the optional
//!   signature, then renames the temp file into place.
//! - `ApplyUpdate(&UpdateInfo) -> Result<()>`: re-verifies checksum, extra
//!   checksums and signature, verifying the primary checksum as SHA-256 (fails
//!   closed when a signature is present and `LAND_UPDATE_PUBLIC_KEY` is unset),
//!   verifies the platform code signature for the host package format through
//!   `PlatformSignature::Verify::Fn`, creates a backup, dispatches on the
//!   platform package format, and rolls back to the backup when the install
//!   step returns `Err`.
//! - `RollbackToBackup(&RollbackState) -> Result<()>` /
//!   `RollbackToVersion(version) -> Result<()>`: verify the backup checksum and
//!   restore the executable, config and data directories; an executable
//!   replace, directory removal or directory copy failure is an `Err`, not a
//!   silently ignored warning.
//! - `CreateBackup` hashes the whole backup tree (executable, `config/`,
//!   `data/`) with a deterministic recursive SHA-256, and `RollbackToBackup`
//!   recomputes that digest before restoring anything; a backup directory or
//!   copy failure returns `Err` instead of producing an incomplete backup.
//! - `VerifyUpdate(file_path, Option<&UpdateInfo>) -> Result<bool>`: returns
//!   `Ok(false)` for a missing or zero-length file; otherwise verifies the
//!   checksum(s), size and, when the `UpdateInfo` carries one, the Ed25519
//!   signature (failing closed without `LAND_UPDATE_PUBLIC_KEY`), and always
//!   verifies the platform code signature for the host package format.
//! - `CancelDownload`, `ResumeDownload`, `StageUpdate`, `CleanupOldUpdates`,
//!   `GetStatus`, `GetUpdateChannel`, `SetUpdateChannel`, `CompareVersions`,
//!   `GetAvailableRollbackVersions`, `GetCacheDirectory`,
//!   `StartBackgroundTasks` and `StopBackgroundTasks` expose the remaining
//!   lifecycle operations. `ResumeDownload` finds the paused download's session
//!   by URL, clears its `cancelled` flag and delegates to `DownloadUpdate`,
//!   which reuses that session id.
//! - Refuses a checksum mismatch when verifying (mechanism: `Result` with
//!   `AirError::Network` or `AirError::Configuration`).
//! - Refuses an unknown checksum algorithm name in
//!   `VerifyChecksumWithAlgorithm` (mechanism: `AirError::Configuration`).
//! - Refuses an invalid Ed25519 signature or key, and refuses a signed package
//!   when `LAND_UPDATE_PUBLIC_KEY` is unset (mechanism: `Result` with
//!   `AirError::Validation` from the shared `UpdateSignature::Verify::Fn`).
//! - Refuses a package whose platform code signature is missing or does not
//!   verify (mechanism: `Result` with `AirError::Validation` from
//!   `PlatformSignature::Verify::Fn`).
//! - Refuses a download when the cache directory cannot be read or the platform
//!   package install fails after backup (mechanism: `Result` plus `match` on
//!   the install result).
//! - Update state machine: `InstallationStatus` moves `NotStarted ->
//!   CheckingPrerequisites -> Downloading -> VerifyingChecksums ->
//!   VerifyingSignature -> Completed` for a download, and `VerifyingChecksums
//!   -> VerifyingSignature -> CreatingBackup -> Installing -> Completed` for an
//!   apply; a failed install moves to `RollingBack` and then `Failed`.
//!
//! ## Limits
//!
//! - Only a failed platform install step (after backup) triggers rollback;
//!   checksum, signature or backup errors return `Err` without rolling back.
//! - `VerifyChecksumWithAlgorithm` rejects an unknown algorithm name with
//!   `AirError::Configuration` instead of skipping it.
//! - The primary `UpdateInfo.checksum` is always verified as SHA-256; the
//!   optional `UpdateInfo.checksums` map may carry `sha512`, `crc32` or legacy
//!   `md5` only for upstream feed compatibility, and those additional checks
//!   are verified alongside (never instead of) the SHA-256 primary checksum and
//!   the Ed25519/platform code signatures.
//! - Disk space is enforced on Windows through `GetDiskFreeSpaceExW` and on
//!   Unix through `statvfs`; a failed free-space probe returns
//!   `AirError::FileSystem`, and a shortfall returns `AirError::Configuration`
//!   on both platforms.
//! - Ed25519 signature verification fails closed when a signature is present
//!   and `LAND_UPDATE_PUBLIC_KEY` is unset (`AirError::Validation`). A package
//!   whose manifest carries no Ed25519 signature is still refused unless its
//!   platform code signature verifies: Windows Authenticode or macOS
//!   Gatekeeper/pkgutil; on Linux `DownloadUpdate` writes the manifest
//!   signature to `<package>.sig`, and a package with neither a `.sig` nor a
//!   `.asc` sidecar fails closed.
//! - Platform install helpers return `Err` when the external tool is missing or
//!   fails, which triggers `ApplyUpdate`'s rollback instead of leaving the
//!   package staged. The Windows updater is spawned detached, so its later exit
//!   status is not observed.
//! - `RollbackToBackup` propagates an executable-replace, directory-removal or
//!   directory-copy failure instead of claiming success.
//! - Telemetry is serialized and logged only in debug builds; no analytics
//!   endpoint is called.
//! - `CheckForUpdates` updates `UpdateStatus` and logs that the frontend should
//!   be notified; it emits no push event or gRPC notification itself. Callers
//!   observe the result through the `CheckForUpdates` RPC reply or
//!   `GetStatus`/`update_available`; no event bus subscription exists.
//! - `SetUpdateChannel` updates the manager's field and persists the channel
//!   through `ApplicationState::UpdateConfiguration`; a persistence failure is
//!   logged and the in-memory field stays changed. The background task polls
//!   the live `Updates` section at most once per minute so interval and
//!   enable/disable changes take effect without a restart. Cache, staging and
//!   backup directories are re-read from the live `Downloader.CacheDirectory`
//!   for each operation (a changed cache directory is expanded and created on
//!   demand); rollback history is still loaded once at startup from the startup
//!   backup directory.

pub mod Methods;

pub mod SelectResumableSession;

pub mod CalculateDirectoryChecksum;

/// Update manager implementation with full lifecycle support
pub struct ManagerUpdateManager {

	/// Application state
	AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,

	/// Current update status
	update_status:Arc<RwLock<UpdateStatus>>,

	/// Update cache directory
	cache_directory:PathBuf,

	/// Staging directory for pre-installation verification
	staging_directory:PathBuf,

	/// Backup directory for rollback capability
	backup_directory:PathBuf,

	/// Active download sessions with resume capability
	download_sessions:Arc<BBTreeMap<String, DownloadSession>>,

	/// Rollback history (max 5 versions)
	rollback_history:Arc<Mutex<RollbackHistory>>,

	/// Update channel configuration
	update_channel:UpdateChannel,

	/// Platform-specific configuration
	platform_config:PlatformConfiguration,

	/// Background task handle for cancellation
	background_task:Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

#[cfg(test)]
mod tests {
	fn Session(
		id: &str,

		url: &str,

		complete: bool,

		cancelled: bool,
	) -> DownloadSession {
		DownloadSession {
			session_id: id.to_string(),

			download_url: url.to_string(),

			temp_path: PathBuf::from(format!("/tmp/{}", id)),

			downloaded_bytes: 10,

			total_bytes: 100,

			complete,

			cancelled,
		}
	}

	#[test]
	fn selects_incomplete_non_cancelled_matching_session() {
		let sessions = vec![
			Session("done", "https://example.test/a", true, false),
			Session("cancelled", "https://example.test/a", false, true),
			Session("other", "https://example.test/b", false, false),
			Session("live", "https://example.test/a", false, false),
		];

		assert_eq!(
			SelectResumableSession(sessions.iter(), "https://example.test/a")
				.map(|session| session.session_id.as_str()),
			Some("live")
		);

		assert!(
			SelectResumableSession(
				sessions.iter(),
				"https://example.test/missing"
			)
			.is_none()
		);
	}

	use super::*;
	use crate::Updates::Manager::UpdateManager::SelectResumableSession::Fn as SelectResumableSession;
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use md5;

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfiguration::PlatformConfiguration,
			PlatformMetadata::ContractPlatformMetadata as PlatformMetadata,
			UpdateChannel::ContractUpdateChannel as UpdateChannel,
			UpdateInfo::ContractUpdateInfoRow as UpdateInfo,
			UpdateStatus::ContractUpdateStatus as UpdateStatus,
			UpdateTelemetry::ContractUpdateTelemetry as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::LifecycleInstallationStatus as InstallationStatus,
			RollbackHistory::LifecycleRollbackHistory as RollbackHistory,
			RollbackState::LifecycleRollbackState as RollbackState,
		},
	},
	dev_log,
};
