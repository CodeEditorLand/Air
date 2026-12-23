//! # LibraryAir::Updates::UpdateManager: update lifecycle authority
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
//!   streams chunks, verifies the primary checksum, every additional checksum
//!   and the optional signature, then renames the temp file into place.
//! - `ApplyUpdate(&UpdateInfo) -> Result<()>`: re-verifies checksum, extra
//!   checksums and signature (fails closed when a signature is present and
//!   `LAND_UPDATE_PUBLIC_KEY` is unset), creates a backup, dispatches on the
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
//!   signature (failing closed without `LAND_UPDATE_PUBLIC_KEY`).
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
//!   `AirError::Validation` or `AirError::Configuration`).
//! - Refuses a download when the cache directory cannot be read or the platform
//!   package install fails after backup (mechanism: `Result` plus `match` on
//!   the install result).
//! - Update state machine: `InstallationStatus` moves `NotStarted ->
//!   CheckingPrerequisites -> Downloading -> VerifyingChecksums ->
//!   VerifyingSignature -> Completed` for a download, and `VerifyingChecksums
//!   -> VerifyingSignature -> CreatingBackup -> Installing -> Completed` for
//!   an apply; a failed install moves to `RollingBack` and then `Failed`.
//!
//! ## Limits
//!
//! - Only a failed platform install step (after backup) triggers rollback;
//!   checksum, signature or backup errors return `Err` without rolling back.
//! - `VerifyChecksumWithAlgorithm` rejects an unknown algorithm name with
//!   `AirError::Configuration` instead of skipping it.
//! - Disk space is enforced on Windows through `GetDiskFreeSpaceExW` and on
//!   Unix through `statvfs`; a failed free-space probe returns
//!   `AirError::FileSystem`, and a shortfall returns `AirError::Configuration`
//!   on both platforms.
//! - Signature verification fails closed when a signature is present and
//!   `LAND_UPDATE_PUBLIC_KEY` is unset (`AirError::Configuration`). A package
//!   whose manifest carries no signature skips signature verification.
//! - Platform install helpers return `Err` when the external tool is missing
//!   or fails, which triggers `ApplyUpdate`'s rollback instead of leaving the
//!   package staged. The Windows updater is spawned detached, so its later
//!   exit status is not observed.
//! - `RollbackToBackup` propagates an executable-replace, directory-removal or
//!   directory-copy failure instead of claiming success.
//! - Telemetry is serialized and logged only in debug builds; no analytics
//!   endpoint is called.
//! - `CheckForUpdates` updates `UpdateStatus` and logs that the frontend
//!   should be notified; it emits no push event or gRPC notification itself.
//!   Callers observe the result through the `CheckForUpdates` RPC reply or
//!   `GetStatus`/`update_available`; no event bus subscription exists.
//! - `SetUpdateChannel` updates the manager's field and persists the channel
//!   through `ApplicationState::UpdateConfiguration`; a persistence failure is
//!   logged and the in-memory field stays changed. The background task polls
//!   the live `Updates` section at most once per minute so interval and
//!   enable/disable changes take effect without a restart. Cache, staging and
//!   backup directories are re-read from the live `Downloader.CacheDirectory`
//!   for each operation (a changed cache directory is expanded and created on
//!   demand); rollback history is still loaded once at startup from the
//!   startup backup directory.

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
use sha2::{Digest, Sha256};
use uuid::Uuid;
use md5;

use crate::{
	AirError,
	ApplicationState::ApplicationState::Struct,
	Configuration::ConfigurationManager,
	Result,
	dev_log,
};
use super::{
	DownloadSession::DownloadSession,
	InstallationStatus::InstallationStatus,
	PackageFormat::PackageFormat,
	PlatformConfig::PlatformConfig,
	PlatformMetadata::Struct as PlatformMetadata,
	RollbackHistory::RollbackHistory,
	RollbackState::Struct as RollbackState,
	UpdateChannel::UpdateChannel,
	UpdateInfo::Struct as UpdateInfo,
	UpdateStatus::Struct as UpdateStatus,
	UpdateTelemetry::Struct as UpdateTelemetry,
};

/// Update manager implementation with full lifecycle support
pub struct UpdateManager {
	/// Application state
	AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,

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
	platform_config:PlatformConfig,

	/// Background task handle for cancellation
	background_task:Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

impl UpdateManager {
	/// Create a new update manager with the directories, rollback history and
	/// status initialised.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the cache path cannot be expanded
	/// or a directory cannot be created, `AirError::FileSystem` when rollback
	/// history cannot be read, and `AirError::Internal` when the service status
	/// cannot be updated.
	pub async fn new(
		AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,
	) -> Result<Self> {
		let ConfigurationSnapshot = AppState.GetConfiguration().await;

		let config = &ConfigurationSnapshot.Updates;

		// Expand cache directory path
		let cache_directory = ConfigurationManager::Struct::ExpandPath(
			&ConfigurationSnapshot.Downloader.CacheDirectory,
		)?;

		// Create cache directory if it doesn't exist
		A!(Configuration(
			tokio::fs::create_dir_all(&cache_directory).await,
			"Failed to create cache directory"
		))?;

		// Create staging directory for pre-installation verification
		let staging_directory = cache_directory.join("staging");

		A!(Configuration(
			tokio::fs::create_dir_all(&staging_directory).await,
			"Failed to create staging directory"
		))?;

		// Create backup directory for rollback
		let backup_directory = cache_directory.join("backups");

		A!(Configuration(
			tokio::fs::create_dir_all(&backup_directory).await,
			"Failed to create backup directory"
		))?;

		// Determine platform-specific configuration
		let PlatformConfig = Self::DetectPlatform();

		let PlatformConfigClone = PlatformConfig.clone();

		// Determine update channel from configuration
		let update_channel = Self::ResolveUpdateChannel(&config.Channel);

		// Load or create rollback history
		let rollback_history_path =
			backup_directory.join("rollback_history.json");

		let rollback_history = if rollback_history_path.exists() {
			serde_json::from_str(
				&tokio::fs::read_to_string(&rollback_history_path)
					.await
					.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to read rollback history: {}",
							e
						))
					})?,
			)
			.unwrap_or_else(|_| {
				RollbackHistory { max_versions:5, versions:Vec::new() }
			})
		} else {
			RollbackHistory { max_versions:5, versions:Vec::new() }
		};

		let manager = Self {
			AppState,

			background_task:Arc::new(Mutex::new(None)),

			backup_directory,

			cache_directory,

			download_sessions:Arc::new(BBTreeMap::new()),

			platform_config:PlatformConfigClone,

			rollback_history:Arc::new(Mutex::new(rollback_history)),

			staging_directory,

			update_channel,

			update_status:Arc::new(RwLock::new(UpdateStatus {
				available_version:None,
				current_version:env!("CARGO_PKG_VERSION").to_string(),
				download_progress:None,
				download_speed:None,
				eta_seconds:None,
				installation_status:InstallationStatus::NotStarted,
				last_check:None,
				last_error:None,
				release_notes:None,
				requires_restart:true,
				update_available:false,
				update_channel,
				update_size:None,
			})),
		};

		// Initialize service status
		manager
			.AppState
			.UpdateServiceStatus(
				"updates",
				crate::ApplicationState::ServiceStatus::Enum::Running,
			)
			.await
			.map_err(|e| AirError::Internal(e.to_string()))?;

		dev_log!(
			"update",
			"[UpdateManager] Update service initialized for platform: {}/{}",
			PlatformConfig.platform,
			PlatformConfig.arch
		);

		Ok(manager)
	}

	/// Detect the current platform and configure platform-specific settings.
	fn DetectPlatform() -> PlatformConfig {
		let platform = if cfg!(target_os = "windows") {
			"windows"
		} else if cfg!(target_os = "macos") {
			"macos"
		} else if cfg!(target_os = "linux") {
			"linux"
		} else {
			"unknown"
		};

		let arch = if cfg!(target_arch = "x86_64") {
			"x64"
		} else if cfg!(target_arch = "aarch64") {
			"arm64"
		} else if cfg!(target_arch = "x86") {
			"ia32"
		} else {
			"unknown"
		};

		let package_format = match (platform, arch) {
			("windows", _) => PackageFormat::WindowsExe,

			("macos", _) => PackageFormat::MacOSDmg,

			("linux", "x64") => PackageFormat::LinuxAppImage,

			("linux", "") => PackageFormat::LinuxAppImage,

			_ => PackageFormat::LinuxAppImage,
		};

		PlatformConfig {
			arch:arch.to_string(),

			package_format,

			platform:platform.to_string(),
		}
	}

	/// Map a configured `Updates.Channel` name onto the update channel enum;
	/// unknown names fall back to `Stable`.
	fn ResolveUpdateChannel(Channel:&str) -> UpdateChannel {
		if Channel == "insiders" {
			UpdateChannel::Insiders
		} else if Channel == "preview" {
			UpdateChannel::Preview
		} else {
			UpdateChannel::Stable
		}
	}

	/// Check for available updates from the configured update server.
	///
	/// Queries the server for the configured channel, skips updates below
	/// `min_compatible_version`, updates status and telemetry, and triggers an
	/// auto-download when configured.
	///
	/// # Errors
	///
	/// Returns a network error when the fetch fails after retries.
	pub async fn CheckForUpdates(&self) -> Result<Option<UpdateInfo>> {
		let config = self.AppState.GetConfiguration().await.Updates.clone();

		let Channel = Self::ResolveUpdateChannel(&config.Channel);

		let start_time = std::time::Instant::now();

		if !config.Enabled {
			dev_log!("update", "[UpdateManager] Updates are disabled");

			return Ok(None);
		}

		dev_log!(
			"update",
			"[UpdateManager] Checking for updates on {} channel",
			Channel.AsStr()
		);

		// Update status
		{
			let mut status = self.update_status.write().await;

			status.last_check = Some(chrono::Utc::now());

			status.last_error = None;

			status.update_channel = Channel;
		}

		// Check update server with resilience patterns
		let update_info = A!(Take_Ok(self.FetchUpdateInfo().await, info, e, {
			dev_log!(
				"update",
				"error: [UpdateManager] Failed to fetch update info: {}",
				e
			);

			{
				let mut status = self.update_status.write().await;

				status.last_error = Some(e.to_string());
			}

			self.RecordTelemetry(
				"check",
				false,
				start_time.elapsed().as_millis() as u64,
				None,
				Some(e.to_string()),
			)
			.await;

			return Err(e);
		}));

		match update_info {
			Some(ref info) => {
				// Verify minimum compatibility
				match info.min_compatible_version {
					Some(ref min_version) => {
						let current_version = env!("CARGO_PKG_VERSION");

						if UpdateManager::CompareVersions(
							current_version,
							min_version,
						) < 0
						{
							dev_log!(
								"update",
								"warn: [UpdateManager] Update requires \
								 minimum version {} but current is {}. \
								 Skipping.",
								min_version,
								current_version
							);

							let mut status = self.update_status.write().await;

							status.last_error = Some(format!(
								"Update requires minimum version {}",
								min_version
							));

							return Ok(None);
						}
					},

					None => {},
				}

				dev_log!(
					"update",
					"[UpdateManager] Update available: {} ({})",
					info.version,
					self.FormatSize(info.size as f64)
				);

				// Update status
				{
					let mut status = self.update_status.write().await;

					status.update_available = true;

					status.available_version = Some(info.version.clone());

					status.update_size = Some(info.size);

					status.release_notes = Some(info.release_notes.clone());

					status.requires_restart = info.requires_restart;
				}

				// Notify Mountain (frontend) about available update
				// This would typically be done via event bus or gRPC
				dev_log!(
					"update",
					"[UpdateManager] Notifying frontend about available update"
				);

				// Record telemetry
				self.RecordTelemetry(
					"check",
					true,
					start_time.elapsed().as_millis() as u64,
					None,
					None,
				)
				.await;

				// Auto-download if configured
				if config.AutoDownload {
					match self.DownloadUpdate(info).await {
						Err(e) => {
							dev_log!(
								"update",
								"error: [UpdateManager] Auto-download failed: \
								 {}",
								e
							); // Don't fail the check, just log the error
						},

						Ok(_) => {},
					}
				}
			},

			None => {
				dev_log!("update", "[UpdateManager] No updates available");

				// Update status
				{
					let mut status = self.update_status.write().await;

					status.update_available = false;

					status.available_version = None;

					status.update_size = None;

					status.release_notes = None;
				}

				// Record telemetry
				self.RecordTelemetry(
					"check",
					true,
					start_time.elapsed().as_millis() as u64,
					None,
					None,
				)
				.await;
			},
		}

		Ok(update_info)
	}

	/// Download an update package with resumable transfer support.
	///
	/// Validates disk space, resumes from a partial temp file, tracks progress
	/// and speed, verifies checksums and optional signature, and renames the
	/// temp file into place.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` on insufficient disk space,
	/// `AirError::FileSystem` on file errors, `AirError::Network` on transfer
	/// or checksum mismatch, and `AirError::Validation` on signature failure.
	pub async fn DownloadUpdate(&self, update_info:&UpdateInfo) -> Result<()> {
		let start_time = std::time::Instant::now();

		// Reuse an incomplete session for the same URL so resume keeps its id
		let session_id = self
			.ResumableSession(&update_info.download_url)
			.map(|session| session.session_id)
			.unwrap_or_else(|| Uuid::new_v4().to_string());

		dev_log!(
			"update",
			"[UpdateManager] Starting download for version {} (session: {})",
			update_info.version,
			session_id
		);

		// Check prerequisites: disk space
		// Need space for download + staging

		self.ValidateDiskSpace(update_info.size * 2).await?;

		// Update status
		{
			let mut status = self.update_status.write().await;

			status.installation_status =
				InstallationStatus::CheckingPrerequisites;

			status.last_error = None;
		}

		// Create temp file path for download
		let temp_path = self
			.cache_directory
			.join(format!("update-{}-temp.bin", update_info.version));

		let final_path = self
			.cache_directory
			.join(format!("update-{}.bin", update_info.version));

		// Check if there's an existing partial download to resume
		let (downloaded_bytes, resume_from_start) = if temp_path.exists() {
			let metadata =
				tokio::fs::metadata(&temp_path).await.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to check temp file: {}",
						e
					))
				})?;

			dev_log!(
				"update",
				"[UpdateManager] Found partial download, resuming from {} \
				 bytes",
				metadata.len()
			);

			(metadata.len(), false)
		} else {
			(0, true)
		};

		// Create or open download session
		{
			let _ = self.download_sessions.insert(
				session_id.clone(),
				DownloadSession {
					cancelled:false,
					complete:false,
					download_url:update_info.download_url.clone(),
					downloaded_bytes,
					session_id:session_id.clone(),
					temp_path:temp_path.clone(),
					total_bytes:update_info.size,
				},
			);
		}

		// Begin download
		let dns_port = crate::HTTP::DNSPort();

		let client = crate::HTTP::SecuredClientWithTimeout(
			dns_port,
			Duration::from_secs(300),
		)
		.map_err(|e| {
			AirError::Network(format!("Failed to create HTTP client: {}", e))
		})?;

		let mut request_builder = client.get(&update_info.download_url);

		// Add range header for resume
		if !resume_from_start {
			request_builder = request_builder
				.header("Range", format!("bytes={}-", downloaded_bytes));
		}

		let response:reqwest::Response =
			request_builder.send().await.map_err(|e| {
				AirError::Network(format!("Failed to start download: {}", e))
			})?;

		if !response.status().is_success() && response.status() != 206 {
			dev_log!(
				"update",
				"error: [UpdateManager] Download failed with status: {}",
				response.status()
			);

			{
				let mut status = self.update_status.write().await;

				status.installation_status =
					InstallationStatus::Failed(format!(
						"Download failed with status: {}",
						response.status()
					));

				status.last_error = Some(format!(
					"Download failed with status: {}",
					response.status()
				));
			}

			self.RecordTelemetry(
				"download",
				false,
				start_time.elapsed().as_millis() as u64,
				None,
				Some("Download failed".to_string()),
			)
			.await;

			return Err(AirError::Network(format!(
				"Download failed with status: {}",
				response.status()
			)));
		}

		let total_size = response.content_length().unwrap_or(update_info.size);

		let initial_downloaded =
			if resume_from_start { 0 } else { downloaded_bytes };

		// Update status to downloading
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::Downloading;

			status.download_progress = Some(
				((downloaded_bytes as f32 / total_size as f32) * 100.0)
					.min(100.0),
			);
		}

		// Progress tracking
		let last_update = Arc::new(Mutex::new(std::time::Instant::now()));

		let last_bytes = Arc::new(Mutex::new(downloaded_bytes));

		// Open or create file
		let mut file = if resume_from_start {
			tokio::fs::File::create(&temp_path).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create update file: {}",
					e
				))
			})?
		} else {
			// Open with append for resume
			tokio::fs::OpenOptions::new()
				.append(true)
				.open(&temp_path)
				.await
				.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to open update file for resume: {}",
						e
					))
				})?
		};

		use tokio::io::AsyncWriteExt;
		use futures_util::StreamExt;

		let mut byte_stream = response.bytes_stream();

		let mut downloaded = initial_downloaded;

		while let Some(chunk_result) = byte_stream.next().await {
			match chunk_result {
				Ok(chunk) => {
					file.write_all({
						let Eliminated:&[u8] = &chunk;

						Eliminated
					})
					.await
					.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to write update file: {}",
							e
						))
					})?;

					downloaded += chunk.len() as u64;

					// Update progress every second
					{
						let mut last_update_guard = last_update.lock().await;

						let mut last_bytes_guard = last_bytes.lock().await;

						if last_update_guard.elapsed() >= Duration::from_secs(1)
						{
							let download_speed =
								(downloaded - *last_bytes_guard) as f64;

							let progress = ((downloaded as f32
								/ total_size as f32)
								* 100.0)
								.min(100.0);

							let eta_seconds = if download_speed > 0.0 {
								Some(
									(total_size - downloaded) as u64
										/ (download_speed as u64).max(1),
								)
							} else {
								None
							};

							{
								let mut status =
									self.update_status.write().await;

								status.download_progress = Some(progress);

								status.download_speed = Some(download_speed);

								status.eta_seconds = eta_seconds;
							}

							dev_log!(
								"update",
								"[UpdateManager] Download progress: {:.1}% \
								 ({}/s, ETA: {:?})",
								progress,
								self.FormatSize(download_speed),
								eta_seconds
							);

							*last_update_guard = std::time::Instant::now();
							*last_bytes_guard = downloaded;
						}
					}

					// Update session
					{
						self.download_sessions.update(
							&session_id,
							|_, session| {
								session.downloaded_bytes = downloaded;
							},
						);
					}
				},

				Err(e) => {
					dev_log!(
						"update",
						"error: [UpdateManager] Download error: {}",
						e
					);

					{
						let mut status = self.update_status.write().await;

						status.installation_status =
							InstallationStatus::Failed(format!(
								"Network error: {}",
								e
							));

						status.last_error =
							Some(format!("Network error: {}", e));
					}

					self.RecordTelemetry(
						"download",
						false,
						start_time.elapsed().as_millis() as u64,
						None,
						Some(e.to_string()),
					)
					.await;

					return Err(AirError::Network(format!(
						"Download error: {}",
						e
					)));
				},
			}
		}

		// Download complete
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::Downloading;

			status.download_progress = Some(100.0);
		}

		dev_log!(
			"update",
			"[UpdateManager] Download completed: {} bytes in {:.2}s",
			downloaded,
			start_time.elapsed().as_secs_f64()
		);

		// Verify download integrity with all checksums
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::VerifyingChecksums;
		}

		self.VerifyChecksum(&temp_path, &update_info.checksum).await?;

		// Verify additional checksums if provided
		for (algorithm, expected_checksum) in &update_info.checksums {
			self.VerifyChecksumWithAlgorithm(
				&temp_path,
				algorithm,
				expected_checksum,
			)
			.await?;
		}

		// Verify cryptographic signature if provided
		match update_info.signature {
			Some(ref signature) => {
				{
					let mut status = self.update_status.write().await;

					status.installation_status =
						InstallationStatus::VerifyingSignature;
				}

				self.VerifySignature(&temp_path, signature).await?;
			},

			None => {},
		}

		// Move temp file to final location (atomic)
		if temp_path.exists() {
			tokio::fs::rename(&temp_path, &final_path).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to finalize download: {}",
					e
				))
			})?;
		}

		// Update session
		{
			self.download_sessions.update(&session_id, |_, session| {
				session.complete = true;
			});
		}

		// Update status to completed
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::Completed;

			status.download_progress = Some(100.0);
		}

		dev_log!(
			"update",
			"[UpdateManager] Update {} downloaded and verified successfully",
			update_info.version
		);

		// Record telemetry
		self.RecordTelemetry(
			"download",
			true,
			start_time.elapsed().as_millis() as u64,
			Some(downloaded),
			None,
		)
		.await;

		Ok(())
	}

	/// Apply an update, rolling back to a fresh backup if installation fails.
	///
	/// Re-verifies checksum, extra checksums and signature (fails closed when a
	/// signature is present and `LAND_UPDATE_PUBLIC_KEY` is unset), creates a
	/// backup, dispatches on the platform package format, and rolls back when
	/// the install step returns an error.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the package or backup is missing,
	/// `AirError::Network`, `AirError::Validation` or `AirError::Configuration`
	/// on verification failure, and `AirError::Internal` when installation and
	/// rollback both fail or the platform format is unavailable.
	pub async fn ApplyUpdate(&self, update_info:&UpdateInfo) -> Result<()> {
		let start_time = std::time::Instant::now();

		let current_version = env!("CARGO_PKG_VERSION");

		dev_log!(
			"update",
			"[UpdateManager] Applying update: {} (from {})",
			update_info.version,
			current_version
		);

		let file_path = self
			.cache_directory
			.join(format!("update-{}.bin", update_info.version));

		// Verify download exists
		if !file_path.exists() {
			dev_log!(
				"update",
				"error: [UpdateManager] Update file not found: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(
				"Update file not found. Please download first.".to_string(),
			));
		}

		// Update status to verifying
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::VerifyingChecksums;

			status.last_error = None;
		}

		// Final verification before applying
		self.VerifyChecksum(&file_path, &update_info.checksum).await?;

		// Verify additional checksums
		for (algorithm, expected_checksum) in &update_info.checksums {
			self.VerifyChecksumWithAlgorithm(
				&file_path,
				algorithm,
				expected_checksum,
			)
			.await?;
		}

		// Verify signature if provided
		match update_info.signature {
			Some(ref signature) => {
				{
					let mut status = self.update_status.write().await;

					status.installation_status =
						InstallationStatus::VerifyingSignature;
				}

				self.VerifySignature(&file_path, signature).await?;
			},

			None => {},
		}

		// Create backup before applying update
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::CreatingBackup;
		}

		let backup_info = self.CreateBackup(current_version).await?;

		dev_log!(
			"update",
			"[UpdateManager] Backup created: {:?}",
			backup_info.backup_path
		);

		// Update status to installing
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::Installing;
		}

		// Apply the update based on platform
		let result = match self.platform_config.package_format {
			#[cfg(target_os = "windows")]
			PackageFormat::WindowsExe => self.ApplyWindowsUpdate(&file_path).await,

			#[cfg(not(target_os = "windows"))]
			PackageFormat::WindowsExe => {
				Err(AirError::Internal(
					"Windows update not available on this platform".to_string(),
				))
			},

			#[cfg(target_os = "macos")]
			PackageFormat::MacOSDmg => self.ApplyMacOSUpdate(&file_path).await,

			#[cfg(not(target_os = "macos"))]
			PackageFormat::MacOSDmg => {
				Err(AirError::Internal(
					"macOS update not available on this platform".to_string(),
				))
			},

			#[cfg(all(target_os = "linux", feature = "appimage"))]
			PackageFormat::LinuxAppImage => {
				self.ApplyLinuxAppImageUpdate(&file_path).await
			},

			#[cfg(not(all(target_os = "linux", feature = "appimage")))]
			PackageFormat::LinuxAppImage => {
				Err(AirError::Internal(
					"Linux AppImage update not available on this platform"
						.to_string(),
				))
			},

			#[cfg(all(target_os = "linux", feature = "deb"))]
			PackageFormat::LinuxDeb => self.ApplyLinuxDebUpdate(&file_path).await,

			#[cfg(not(all(target_os = "linux", feature = "deb")))]
			PackageFormat::LinuxDeb => {
				Err(AirError::Internal(
					"Linux DEB update not available on this platform"
						.to_string(),
				))
			},

			#[cfg(all(target_os = "linux", feature = "rpm"))]
			PackageFormat::LinuxRpm => self.ApplyLinuxRpmUpdate(&file_path).await,

			#[cfg(not(all(target_os = "linux", feature = "rpm")))]
			PackageFormat::LinuxRpm => {
				Err(AirError::Internal(
					"Linux RPM update not available on this platform"
						.to_string(),
				))
			},
		};

		match result {
			Err(e) => {
				dev_log!(
					"update",
					"error: [UpdateManager] Installation failed, initiating \
					 rollback: {}",
					e
				);

				// Update status to rolling back
				{
					let mut status = self.update_status.write().await;

					status.installation_status =
						InstallationStatus::RollingBack;
				}

				// Rollback to the backup
				match self.RollbackToBackup(&backup_info).await {
					Err(rollback_err) => {
						dev_log!(
							"update",
							"error: [UpdateManager] Rollback also failed: {}",
							rollback_err
						);

						// Critical error - both update and rollback failed
						{
							let mut status = self.update_status.write().await;

							status.installation_status =
								InstallationStatus::Failed(format!(
									"Installation failed and rollback \
									 failed: {} / {}",
									e, rollback_err
								));

							status.last_error = Some(format!(
								"Installation failed and rollback failed"
							));
						}

						self.RecordTelemetry(
							"install",
							false,
							start_time.elapsed().as_millis() as u64,
							None,
							Some(format!(
								"Update and rollback failed: {}",
								rollback_err
							)),
						)
						.await;

						return Err(AirError::Internal(format!(
							"Installation failed and rollback failed: {} / {}",
							e, rollback_err
						)));
					},

					Ok(_) => {
						dev_log!(
							"update",
							"[UpdateManager] Rollback successful"
						);

						{
							let mut status = self.update_status.write().await;

							status.installation_status =
								InstallationStatus::Failed(format!(
									"Installation failed, rollback \
									 successful: {}",
									e
								));

							status.last_error = Some(e.to_string());
						}

						self.RecordTelemetry(
							"install",
							false,
							start_time.elapsed().as_millis() as u64,
							None,
							Some(e.to_string()),
						)
						.await;

						return Err(AirError::Internal(format!(
							"Installation failed, rollback successful: {}",
							e
						)));
					},
				}
			},

			Ok(_) => {},
		}

		// Update successful - add to rollback history
		{
			let mut history = self.rollback_history.lock().await;

			let Evicted = history.Record(backup_info);

			drop(history);

			for old_backup in Evicted {
				// Clean up old backup directory
				let _ =
					tokio::fs::remove_dir_all(&old_backup.backup_path).await;
			}
		}

		// Save rollback history
		let BackupDirectory = self.LiveBackupDirectory().await?;

		let history_path = BackupDirectory.join("rollback_history.json");

		let history = self.rollback_history.lock().await;

		let history_json = serde_json::to_string(&*history).map_err(|e| {
			AirError::Internal(format!(
				"Failed to serialize rollback history: {}",
				e
			))
		})?;

		drop(history);

		tokio::fs::write(&history_path, history_json).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to save rollback history: {}",
				e
			))
		})?;

		// Update current version in status
		{
			let mut status = self.update_status.write().await;

			status.current_version = update_info.version.clone();

			status.installation_status = InstallationStatus::Completed;
		}

		dev_log!(
			"update",
			"[UpdateManager] Update {} applied successfully in {:.2}s",
			update_info.version,
			start_time.elapsed().as_secs_f64()
		);

		// Record telemetry
		self.RecordTelemetry(
			"install",
			true,
			start_time.elapsed().as_millis() as u64,
			Some(update_info.size),
			None,
		)
		.await;

		Ok(())
	}

	/// Fetch update information from the configured update server.
	///
	/// Queries the server with platform, architecture, version and channel,
	/// retries up to `MaxRetries` with exponential backoff, and returns
	/// `Ok(Some)` only when the manifest version is newer than the running
	/// build.
	async fn FetchUpdateInfo(&self) -> Result<Option<UpdateInfo>> {
		let config = self.AppState.GetConfiguration().await.Updates.clone();

		let Channel = Self::ResolveUpdateChannel(&config.Channel);

		// Setup resilience patterns
		let retry_policy = crate::Resilience::Retry::RetryPolicy {
			BackoffMultiplier:2.0,

			BudgetPerMinute:50,

			ErrorClassification:std::collections::HashMap::new(),

			InitialIntervalMs:1000,

			JitterFactor:0.1,

			MaxIntervalMs:16000,

			MaxRetries:3,
		};

		let _retry_manager =
			crate::Resilience::Retry::RetryManager::new(retry_policy.clone());

		let circuit_breaker = crate::Resilience::CircuitBreaker::CircuitBreaker::new(
			"updates".to_string(),

			crate::Resilience::CircuitBreakerConfig::CircuitBreakerConfig::default(),
		);

		let current_version = env!("CARGO_PKG_VERSION");

		let mut attempt = 0;

		loop {
			// Check circuit breaker state before attempting request
			if circuit_breaker.GetState().await
				== crate::Resilience::CircuitState::Enum::Open
			{
				if !circuit_breaker.AttemptRecovery().await {
					dev_log!(
						"update",
						"warn: [UpdateManager] Circuit breaker is open, \
						 skipping update check"
					);

					return Ok(None);
				}
			}

			// Build request URL with all necessary parameters
			let update_url = format!(
				"{}/check?version={}&platform={}&arch={}&channel={}",
				config.UpdateServerURL,
				current_version,
				self.platform_config.platform,
				self.platform_config.arch,
				Channel.AsStr()
			);

			let client = crate::HTTP::SecuredClientWithTimeout(
				crate::HTTP::DNSPort(),
				Duration::from_secs(30),
			)
			.map_err(|e| {
				AirError::Network(format!(
					"Failed to create HTTP client: {}",
					e
				))
			})?;

			match client.get(&update_url).send().await {
				Ok(response) => {
					let status:reqwest::StatusCode = response.status();

					match status {
						reqwest::StatusCode::NO_CONTENT => {
							// No update available (up to date)
							circuit_breaker.RecordSuccess().await;

							dev_log!(
								"update",
								"[UpdateManager] Server reports no updates \
								 available"
							);

							return Ok(None);
						},

						status if status.is_success() => {
							// Parse update information
							match response.json::<UpdateInfo>().await {
								Ok(update_info) => {
									circuit_breaker.RecordSuccess().await;

									// Check if update is actually newer
									if UpdateManager::CompareVersions(
										current_version,
										&update_info.version,
									) < 0
									{
										dev_log!(
											"update",
											"[UpdateManager] Update \
											 available: {} -> {}",
											current_version,
											update_info.version
										);

										return Ok(Some(update_info));
									} else {
										dev_log!(
											"update",
											"[UpdateManager] Server returned \
											 same or older version: {}",
											update_info.version
										);

										return Ok(None);
									}
								},

								Err(e) => {
									circuit_breaker.RecordFailure().await;

									dev_log!(
										"update",
										"error: [UpdateManager] Failed to \
										 parse update info: {}",
										e
									);

									if attempt < retry_policy.MaxRetries {
										attempt += 1;

										sleep(Duration::from_millis(
											retry_policy.InitialIntervalMs
												* 2_u32.pow(attempt as u32)
													as u64,
										))
										.await;

										continue;
									} else {
										return Err(AirError::Network(
											format!(
												"Failed to parse update info \
												 after retries: {}",
												e
											),
										));
									}
								},
							}
						},

						status => {
							circuit_breaker.RecordFailure().await;

							dev_log!(
								"update",
								"warn: [UpdateManager] Update server returned \
								 status: {}",
								status
							);

							if attempt < retry_policy.MaxRetries {
								attempt += 1;

								sleep(Duration::from_millis(
									retry_policy.InitialIntervalMs
										* 2_u32.pow(attempt as u32) as u64,
								))
								.await;

								continue;
							} else {
								return Ok(None);
							}
						},
					}
				},

				Err(e) => {
					circuit_breaker.RecordFailure().await;

					dev_log!(
						"update",
						"warn: [UpdateManager] Failed to check for updates: {}",
						e
					);

					if attempt < retry_policy.MaxRetries {
						attempt += 1;

						sleep(Duration::from_millis(
							retry_policy.InitialIntervalMs
								* 2_u32.pow(attempt as u32) as u64,
						))
						.await;

						continue;
					} else {
						return Ok(None);
					}
				},
			}
		}
	}

	/// Verify a file's SHA-256 checksum, case-insensitively against
	/// `<expected_checksum>`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read and
	/// `AirError::Network` when the digest differs.
	async fn VerifyChecksum(
		&self,

		file_path:&Path,

		expected_checksum:&str,
	) -> Result<()> {
		let content = tokio::fs::read(file_path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read update file for checksum: {}",
				e
			))
		})?;

		let actual_checksum = self.CalculateSha256(&content);

		if actual_checksum.to_lowercase() != expected_checksum.to_lowercase() {
			dev_log!(
				"update",
				"error: [UpdateManager] Checksum verification failed: \
				 expected {}, got {}",
				expected_checksum,
				actual_checksum
			);

			return Err(AirError::Network(
				"Update checksum verification failed".to_string(),
			));
		}

		dev_log!(
			"update",
			"[UpdateManager] Checksum verified: {}",
			actual_checksum
		);

		Ok(())
	}

	/// Verify a file checksum with the named algorithm (`sha256`, `sha512`,
	/// `md5` or `crc32`); an unknown name is rejected with
	/// `AirError::Configuration`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read,
	/// `AirError::Configuration` for an unknown algorithm and
	/// `AirError::Network` when the digest differs.
	async fn VerifyChecksumWithAlgorithm(
		&self,

		file_path:&Path,

		algorithm:&str,

		expected_checksum:&str,
	) -> Result<()> {
		let content = tokio::fs::read(file_path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read update file for {} checksum: {}",
				algorithm, e
			))
		})?;

		let actual_checksum = match algorithm.to_lowercase().as_str() {
			"sha256" => self.CalculateSha256(&content),

			"sha512" => self.CalculateSha512(&content),

			"md5" => self.CalculateMd5(&content),

			"crc32" => self.CalculateCrc32(&content),

			_ => {
				dev_log!(
					"update",
					"error: [UpdateManager] Unknown checksum algorithm: {}",
					algorithm
				);

				return Err(AirError::Configuration(format!(
					"Unknown checksum algorithm: {}",
					algorithm
				)));
			},
		};

		if actual_checksum.to_lowercase() != expected_checksum.to_lowercase() {
			dev_log!(
				"update",
				"error: [UpdateManager] {} checksum verification failed: \
				 expected {}, got {}",
				algorithm,
				expected_checksum,
				actual_checksum
			);

			return Err(AirError::Network(format!(
				"{} checksum verification failed",
				algorithm
			)));
		}

		dev_log!(
			"update",
			"[UpdateManager] {} checksum verified: {}",
			algorithm,
			actual_checksum
		);

		Ok(())
	}

	/// Verify an Ed25519 signature of the package against the base64 public
	/// key in `LAND_UPDATE_PUBLIC_KEY`.
	///
	/// When the variable is unset, verification fails closed with
	/// `AirError::Configuration`; a signed package is never accepted without a
	/// configured key.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `LAND_UPDATE_PUBLIC_KEY` is unset
	/// or is not a valid base64 key, `AirError::Validation` for an invalid
	/// signature encoding or failed verification, and `AirError::FileSystem`
	/// when the file cannot be read.
	async fn VerifySignature(
		&self,

		file_path:&Path,

		signature:&str,
	) -> Result<()> {
		use base64::Engine;

		// The Ed25519 public key is deployment configuration, not source: a
		// signed package with no configured key must fail closed instead of
		// being accepted unverified.
		let EncodedKey = match std::env::var("LAND_UPDATE_PUBLIC_KEY") {
			Ok(Key) if !Key.trim().is_empty() => Key,

			_ => {
				dev_log!(
					"update",
					"error: [UpdateManager] LAND_UPDATE_PUBLIC_KEY is not set; \
					 refusing to verify a signed update"
				);

				return Err(AirError::Configuration(
					"LAND_UPDATE_PUBLIC_KEY is not set; update signature \
					 cannot be verified"
						.to_string(),
				));
			},
		};

		let Decode = base64::engine::general_purpose::STANDARD;

		let PublicKey = Decode.decode(EncodedKey.trim()).map_err(|Error| {
			AirError::Configuration(format!(
				"Invalid LAND_UPDATE_PUBLIC_KEY (base64): {}",
				Error
			))
		})?;

		let SignatureBytes =
			Decode.decode(signature.trim()).map_err(|Error| {
				AirError::Validation(format!(
					"Invalid update signature encoding: {}",
					Error
				))
			})?;

		let Contents = tokio::fs::read(file_path).await.map_err(|Error| {
			AirError::FileSystem(format!(
				"Cannot read update package for signature verification: {}",
				Error
			))
		})?;

		ring::signature::UnparsedPublicKey::new(
			&ring::signature::ED25519,
			&PublicKey,
		)
		.verify(&Contents, &SignatureBytes)
		.map_err(|_| {
			AirError::Validation(format!(
				"Update signature did not verify for {:?}",
				file_path
			))
		})
	}

	/// Create a timestamped backup of the executable, config directories and
	/// data directories, and return its rollback record.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when a directory cannot be created or
	/// files cannot be copied, and propagates `CalculateFileChecksum`'s error
	/// when the backup path cannot be read.
	async fn CreateBackup(&self, version:&str) -> Result<RollbackState> {
		let timestamp = chrono::Utc::now();

		let backup_dir_name =
			format!("backup-{}-{}", version, timestamp.format("%Y%m%d_%H%M%S"));

		let backup_path =
			self.LiveBackupDirectory().await?.join(&backup_dir_name);

		dev_log!(
			"update",
			"[UpdateManager] Creating backup: {}",
			backup_dir_name
		);

		// Create backup directory
		tokio::fs::create_dir_all(&backup_path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create backup directory: {}",
				e
			))
		})?;

		// Get application executable path
		let exe_path = std::env::current_exe().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to get executable path: {}",
				e
			))
		})?;

		// Copy executable to backup
		let backup_exe = backup_path.join(A!(exe_path.file_name() |> Default));

		tokio::fs::copy(&exe_path, &backup_exe).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to backup executable: {}", e))
		})?;

		// Backup additional components
		// Configuration files
		let config_dirs = vec![
			A!(dirs::config_dir() |> Default).join("FIDDEE"),
			A!(dirs::home_dir() |> Default).join(".config/land"),
		];

		for config_dir in config_dirs {
			if config_dir.exists() {
				let backup_config = backup_path.join("config");

				tokio::fs::create_dir_all(&backup_config).await.map_err(
					|e| {
						AirError::FileSystem(format!(
							"Failed to create backup config directory: {}",
							e
						))
					},
				)?;

				Self::CopyDirectoryRecursive(&config_dir, &backup_config)
					.await?;

				dev_log!(
					"update",
					"[UpdateManager] Backed up config directory: {:?}",
					config_dir
				);
			}
		}

		// Data directories
		let data_dirs = vec![
			A!(dirs::data_local_dir() |> Default).join("FIDDEE"),
			A!(dirs::home_dir() |> Default).join(".local/share/land"),
		];

		for data_dir in data_dirs {
			if data_dir.exists() {
				let backup_data = backup_path.join("data");

				tokio::fs::create_dir_all(&backup_data).await.map_err(
					|e| {
						AirError::FileSystem(format!(
							"Failed to create backup data directory: {}",
							e
						))
					},
				)?;

				Self::CopyDirectoryRecursive(&data_dir, &backup_data).await?;

				dev_log!(
					"update",
					"[UpdateManager] Backed up data directory: {:?}",
					data_dir
				);
			}
		}

		// Calculate checksum of backup for verification during rollback
		let checksum = self.CalculateFileChecksum(&backup_path).await?;

		dev_log!(
			"update",
			"[UpdateManager] Backup created at: {:?}",
			backup_path
		);

		Ok(RollbackState {
			backup_path,
			checksum,
			timestamp,
			version:version.to_string(),
		})
	}

	/// Roll back to the version captured in `<backup_info>`.
	///
	/// Verifies the backup checksum, restores the executable, then replaces the
	/// config and data directories from the backup. Every restore step is
	/// checked: a failure to replace the executable, remove an existing
	/// directory or copy a directory returns `Err` instead of being ignored.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the backup checksum does not match or
	/// the executable cannot be replaced, and `AirError::FileSystem` when the
	/// current executable path or backup executable cannot be resolved, or a
	/// config/data directory cannot be removed or copied.
	pub async fn RollbackToBackup(
		&self,

		backup_info:&RollbackState,
	) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Rolling back to version: {} from: {:?}",
			backup_info.version,
			backup_info.backup_path
		);

		// Verify backup integrity
		let current_checksum =
			self.CalculateFileChecksum(&backup_info.backup_path).await?;

		if current_checksum != backup_info.checksum {
			return Err(AirError::Internal(format!(
				"Backup integrity check failed: expected {}, got {}",
				backup_info.checksum, current_checksum
			)));
		}

		// Get application executable path
		let exe_path = std::env::current_exe().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to get executable path: {}",
				e
			))
		})?;

		let backup_exe =
			backup_info.backup_path.join(A!(exe_path.file_name() |> Default));

		A!(Guard(
			backup_exe.exists(),
			AirError::FileSystem("Backup executable not found".to_string())
		));

		// Restore executable from backup. A failure here must not be reported as
		// a successful rollback: on Windows the running image may be locked, so
		// the caller has to know the executable was not restored.
		match tokio::fs::copy(&backup_exe, &exe_path).await {
			Ok(_) => {
				dev_log!(
					"update",
					"[UpdateManager] Executable restored from backup"
				);
			},

			Err(e) => {
				dev_log!(
					"update",
					"error: [UpdateManager] Failed to restore executable: {}",
					e
				);

				return Err(AirError::Internal(format!(
					"Failed to restore executable {:?} from {:?}: {}",
					exe_path, backup_exe, e
				)));
			},
		}

		// Restore configuration files
		let backup_config = backup_info.backup_path.join("config");

		if backup_config.exists() {
			let config_dirs = vec![
				A!(dirs::config_dir() |> Default).join("FIDDEE"),
				A!(dirs::home_dir() |> Default).join(".config/land"),
			];

			for config_dir in config_dirs {
				// Remove existing config and restore from backup
				if config_dir.exists() {
					tokio::fs::remove_dir_all(&config_dir)
						.await
						.map_err(|e| {
							AirError::FileSystem(format!(
								"Failed to remove config directory {:?}: {}",
								config_dir, e
							))
						})?;
				}

				Self::CopyDirectoryRecursive(&backup_config, &config_dir)
					.await?;

				dev_log!(
					"update",
					"[UpdateManager] Restored config directory: {:?}",
					config_dir
				);
			}
		}

		// Restore data directories
		let backup_data = backup_info.backup_path.join("data");

		if backup_data.exists() {
			let data_dirs = vec![
				A!(dirs::data_local_dir() |> Default).join("FIDDEE"),
				A!(dirs::home_dir() |> Default).join(".local/share/land"),
			];

			for data_dir in data_dirs {
				// Remove existing data and restore from backup
				if data_dir.exists() {
					tokio::fs::remove_dir_all(&data_dir).await.map_err(
						|e| {
							AirError::FileSystem(format!(
								"Failed to remove data directory {:?}: {}",
								data_dir, e
							))
						},
					)?;
				}

				Self::CopyDirectoryRecursive(&backup_data, &data_dir).await?;

				dev_log!(
					"update",
					"[UpdateManager] Restored data directory: {:?}",
					data_dir
				);
			}
		}

		dev_log!(
			"update",
			"[UpdateManager] Rollback to version {} completed",
			backup_info.version
		);

		Ok(())
	}

	/// Roll back to `<version>` by finding its entry in the rollback history.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when no backup exists for `<version>`
	/// and propagates `RollbackToBackup`'s error.
	pub async fn RollbackToVersion(&self, version:&str) -> Result<()> {
		let history = self.rollback_history.lock().await;

		let backup_info = history
			.versions
			.iter()
			.find(|state| state.version == version)
			.ok_or_else(|| {
				AirError::FileSystem(format!(
					"No backup found for version {}",
					version
				))
			})?;

		let info = backup_info.clone();

		drop(history);

		self.RollbackToBackup(&info).await
	}

	/// Return the versions currently listed in the rollback history.
	pub async fn GetAvailableRollbackVersions(&self) -> Vec<String> {
		self.rollback_history
			.lock()
			.await
			.versions
			.iter()
			.map(|state| state.version.clone())
			.collect()
	}

	/// Validate free disk space against `<required_bytes>` on Windows
	/// (`GetDiskFreeSpaceExW`) and Unix (`statvfs`).
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when cache metadata cannot be read or the
	/// platform free-space probe fails, and `AirError::Configuration` when free
	/// space is below `<required_bytes>`.
	async fn ValidateDiskSpace(&self, required_bytes:u64) -> Result<()> {
		// Get disk space information
		let CacheDirectory = self.LiveCacheDirectory().await?;

		let metadata =
			tokio::fs::metadata(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to get cache directory info: {}",
					e
				))
			})?;

		let _ = &metadata;

		#[cfg(target_os = "windows")]
		let free_space = self.GetDiskSpaceWindows(&CacheDirectory)?;

		#[cfg(not(target_os = "windows"))]
		let free_space = {
			use std::{
				ffi::CString,
				os::unix::{ffi::OsStrExt, fs::MetadataExt},
			};

			let _device_id = metadata.dev();

			// Get free space on Unix-like systems using statvfs. The path
			// must be a NUL-terminated C string: a Rust string's buffer has
			// no terminator, so passing its pointer directly read past the
			// end of the allocation. Use the OS string bytes so a non-UTF-8
			// cache directory is not lossily rewritten.
			let CacheCString =
				CString::new(CacheDirectory.as_os_str().as_bytes()).map_err(
					|Error| {
						AirError::FileSystem(format!(
							"Failed to convert cache path for statvfs: {}",
							Error
						))
					},
				)?;

			let mut stat:libc::statvfs = unsafe { std::mem::zeroed() };

			let result =
				unsafe { libc::statvfs(CacheCString.as_ptr(), &mut stat) };

			if result != 0 {
				return Err(AirError::FileSystem(format!(
					"Failed to read free disk space at {:?}: {}",
					CacheDirectory,
					std::io::Error::last_os_error()
				)));
			}

			stat.f_bavail as u64 * stat.f_bsize as u64
		};

		if free_space < required_bytes {
			return Err(AirError::Configuration(format!(
				"Insufficient disk space: required {} bytes, available {} bytes",
				required_bytes, free_space
			)));
		}

		dev_log!(
			"update",
			"[UpdateManager] Disk space check passed: {} bytes available, {} \
			 bytes required",
			free_space,
			required_bytes
		);

		Ok(())
	}

	/// Return the free bytes available on the volume holding `path` through
	/// `GetDiskFreeSpaceExW`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the Win32 call reports failure.
	#[cfg(target_os = "windows")]
	fn GetDiskSpaceWindows(&self, path:&Path) -> Result<u64> {
		use std::os::windows::ffi::OsStrExt;

		use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

		let PathWide:Vec<u16> =
			path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

		let mut FreeBytesAvailable:u64 = 0;

		let mut TotalBytes:u64 = 0;

		let mut TotalFreeBytes:u64 = 0;

		let Result = unsafe {
			GetDiskFreeSpaceExW(
				windows::core::PCWSTR(PathWide.as_ptr()),
				Some(&mut FreeBytesAvailable as *mut u64),
				Some(&mut TotalBytes as *mut u64),
				Some(&mut TotalFreeBytes as *mut u64),
			)
		};

		if let Err(Error) = Result {
			return Err(AirError::FileSystem(format!(
				"Failed to read free disk space at {:?}: {}",
				path, Error
			)));
		}

		let _ = (TotalBytes, TotalFreeBytes);

		Ok(FreeBytesAvailable)
	}

	/// Verify an update file: returns `Ok(false)` when the file is missing or
	/// empty, otherwise checks the optional `UpdateInfo` checksum(s), size and
	/// Ed25519 signature.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when metadata cannot be read,
	/// `AirError::Configuration` when the checksum or size differs or a signed
	/// package has no `LAND_UPDATE_PUBLIC_KEY`, `AirError::Network` from an
	/// additional-checksum mismatch, and `AirError::Validation` when the
	/// signature does not verify.
	pub async fn VerifyUpdate(
		&self,

		file_path:&str,

		update_info:Option<&UpdateInfo>,
	) -> Result<bool> {
		let path = PathBuf::from(file_path);

		if !path.exists() {
			return Ok(false);
		}

		let metadata = tokio::fs::metadata(&path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read update file metadata: {}",
				e
			))
		})?;

		if metadata.len() == 0 {
			return Ok(false);
		}

		// Verify checksums if UpdateInfo is provided
		match update_info {
			Some(info) => {
				if !info.checksum.is_empty() {
					let actual_checksum =
						self.CalculateFileChecksum(&path).await?;

					if actual_checksum != info.checksum {
						return Err(AirError::Configuration(format!(
							"Checksum verification failed: expected {}, got {}",
							info.checksum, actual_checksum
						)));
					}
				}

				// Verify additional checksums
				for (algorithm, expected_checksum) in &info.checksums {
					self.VerifyChecksumWithAlgorithm(
						&path,
						algorithm,
						expected_checksum,
					)
					.await?;
				}

				// Verify file size matches expected
				match Some(info.size) {
					Some(expected_size) => {
						if metadata.len() != expected_size {
							return Err(AirError::Configuration(format!(
								"File size mismatch: expected {}, got {}",
								expected_size,
								metadata.len()
							)));
						}
					},

					None => {},
				}

				// Verify the Ed25519 signature when the manifest carries one;
				// a signed package fails closed without a public key.
				if let Some(signature) = info.signature.as_ref() {
					self.VerifySignature(&path, signature).await?;
				}
			},

			None => {},
		}

		Ok(true)
	}

	/// Platform-specific update installation for Windows
	#[cfg(target_os = "windows")]
	async fn ApplyWindowsUpdate(&self, file_path:&Path) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Windows update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] Windows update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"Windows update package not found: {:?}",
				file_path
			)));
		}

		let Updater = std::env::var("LAND_WINDOWS_UPDATER")
			.unwrap_or_else(|_| "updater.exe".to_string());

		// The updater must outlive this process to replace running files, so
		// spawn it and return without waiting for it.
		match tokio::process::Command::new(&Updater)
			.arg("--install")
			.arg(file_path)
			.spawn()
		{
			Ok(mut Child) => {
				dev_log!(
					"update",
					"[UpdateManager] Windows updater started (pid {:?})",
					Child.id()
				);

				Ok(())
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cannot start '{}' ({}); update \
					 package remains staged at {:?}",
					Updater,
					Error,
					file_path
				);

				Err(AirError::Internal(format!(
					"Windows updater '{}' could not be started: {}",
					Updater, Error
				)))
			},
		}
	}

	/// Platform-specific update installation for macOS
	#[cfg(target_os = "macos")]
	async fn ApplyMacOSUpdate(&self, file_path:&Path) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing macOS update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] macOS update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"macOS update package not found: {:?}",
				file_path
			)));
		}

		let MountOutput = match tokio::process::Command::new("hdiutil")
			.arg("attach")
			.arg("-nobrowse")
			.arg("-noautoopen")
			.arg(file_path)
			.output()
			.await
		{
			Ok(Output) if Output.status.success() => {
				String::from_utf8_lossy(&Output.stdout).into_owned()
			},

			Ok(Output) => {
				dev_log!(
					"update",
					"error: [UpdateManager] hdiutil attach failed: {}",
					String::from_utf8_lossy(&Output.stderr)
				);

				return Err(AirError::Internal(format!(
					"hdiutil attach failed for {:?}: {}",
					file_path,
					String::from_utf8_lossy(&Output.stderr)
				)));
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] hdiutil is unavailable ({}); \
					 update package remains staged at {:?}",
					Error,
					file_path
				);

				return Err(AirError::Internal(format!(
					"hdiutil is unavailable: {}",
					Error
				)));
			},
		};

		let MountPoint = A!(MountOutput
			.lines()
			.filter_map(|Line| Line.split(char::from(9)).last())
			.find(|Entry| Entry.starts_with("/Volumes/"))
			|> Default)
		.trim()
		.to_string();

		if MountPoint.is_empty() {
			dev_log!(
				"update",
				"error: [UpdateManager] hdiutil reported no mount point; \
				 update package remains staged"
			);

			return Err(AirError::Internal(format!(
				"hdiutil reported no mount point for {:?}",
				file_path
			)));
		}

		let Destination = std::env::var("LAND_MACOS_INSTALL_DIR")
			.unwrap_or_else(|_| "/Applications".to_string());

		let Bundle = std::fs::read_dir(&MountPoint)
			.ok()
			.and_then(|Entries| {
				Entries.filter_map(|Entry| Entry.ok()).find(|Entry| {
					Entry.path().extension().and_then(|E| E.to_str())
						== Some("app")
				})
			})
			.map(|Entry| Entry.path());

		let Bundle = A!(Take_Some_Or(Bundle, Path, {
			dev_log!(
				"update",
				"error: [UpdateManager] no .app bundle found at {:?}",
				MountPoint
			);

			let _ = tokio::process::Command::new("hdiutil")
				.arg("detach")
				.arg(&MountPoint)
				.output()
				.await;

			return Err(AirError::Internal(format!(
				"no .app bundle found at {:?}",
				MountPoint
			)));
		}));

		match tokio::process::Command::new("cp")
			.arg("-R")
			.arg(&Bundle)
			.arg(&Destination)
			.output()
			.await
		{
			Ok(Output) if Output.status.success() => {
				dev_log!(
					"update",
					"[UpdateManager] installed {:?} into {}",
					Bundle,
					Destination
				);
			},

			Ok(Output) => {
				let Detail = String::from_utf8_lossy(&Output.stderr).into_owned();

				dev_log!(
					"update",
					"error: [UpdateManager] copying {:?} failed: {}",
					Bundle,
					Detail
				);

				let _ = tokio::process::Command::new("hdiutil")
					.arg("detach")
					.arg(&MountPoint)
					.output()
					.await;

				return Err(AirError::Internal(format!(
					"copying {:?} into {} failed: {}",
					Bundle, Destination, Detail
				)));
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cp failed ({}); update package \
					 remains staged at {:?}",
					Error,
					file_path
				);

				let _ = tokio::process::Command::new("hdiutil")
					.arg("detach")
					.arg(&MountPoint)
					.output()
					.await;

				return Err(AirError::Internal(format!(
					"cp is unavailable: {}",
					Error
				)));
			},
		}

		match tokio::process::Command::new("hdiutil")
			.arg("detach")
			.arg(&MountPoint)
			.output()
			.await
		{
			Err(Error) => {
				dev_log!(
					"update",
					"warn: [UpdateManager] could not detach {:?}: {}",
					MountPoint,
					Error
				);
			},

			Ok(_) => {},
		}

		Ok(())
	}

	/// Platform-specific update installation for Linux (AppImage)
	#[cfg(all(target_os = "linux", feature = "appimage"))]
	async fn ApplyLinuxAppImageUpdate(&self, file_path:&Path) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Linux AppImage update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] AppImage update package is missing: \
				 {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"AppImage update package not found: {:?}",
				file_path
			)));
		}

		let Current = match std::env::var("LAND_APPIMAGE_PATH") {
			Ok(Path) => PathBuf::from(Path),

			Err(_) => {
				dev_log!(
					"update",
					"error: [UpdateManager] LAND_APPIMAGE_PATH is not set; \
					 cannot replace the running AppImage, package remains \
					 staged at {:?}",
					file_path
				);

				return Err(AirError::Configuration(
					"LAND_APPIMAGE_PATH is not set; cannot replace the running \
					 AppImage"
						.to_string(),
				));
			},
		};

		use std::os::unix::fs::PermissionsExt;

		match std::fs::set_permissions(
			file_path,
			std::fs::Permissions::from_mode(0o755),
		) {
			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cannot make {:?} executable ({}); \
					 manual installation required",
					file_path,
					Error
				);

				return Err(AirError::Internal(format!(
					"cannot make {:?} executable: {}",
					file_path, Error
				)));
			},

			Ok(_) => {},
		}

		match tokio::fs::rename(file_path, &Current).await {
			Ok(()) => {
				dev_log!(
					"update",
					"[UpdateManager] AppImage replaced at {:?}",
					Current
				);

				Ok(())
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cannot replace {:?} with {:?} \
					 ({}); manual installation required",
					Current,
					file_path,
					Error
				);

				Err(AirError::Internal(format!(
					"cannot replace {:?} with {:?}: {}",
					Current, file_path, Error
				)))
			},
		}
	}

	/// Platform-specific update installation for Linux (DEB)
	#[cfg(all(target_os = "linux", feature = "deb"))]
	async fn ApplyLinuxDebUpdate(&self, file_path:&Path) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Linux DEB update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] DEB update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"DEB update package not found: {:?}",
				file_path
			)));
		}

		let Installer = std::env::var("LAND_DEB_INSTALLER")
			.unwrap_or_else(|_| "pkexec".to_string());

		match tokio::process::Command::new(&Installer)
			.arg("dpkg")
			.arg("-i")
			.arg(file_path)
			.output()
			.await
		{
			Ok(Output) if Output.status.success() => {
				dev_log!(
					"update",
					"[UpdateManager] DEB update installed: {:?}",
					file_path
				);

				Ok(())
			},

			Ok(Output) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{} dpkg -i' failed: {}; package \
					 remains staged at {:?}",
					Installer,
					String::from_utf8_lossy(&Output.stderr),
					file_path
				);

				Err(AirError::Internal(format!(
					"'{} dpkg -i' failed: {}",
					Installer,
					String::from_utf8_lossy(&Output.stderr)
				)))
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{}' is unavailable ({}); package \
					 remains staged at {:?}",
					Installer,
					Error,
					file_path
				);

				Err(AirError::Internal(format!(
					"'{}' is unavailable: {}",
					Installer, Error
				)))
			},
		}
	}

	/// Platform-specific update installation for Linux (RPM)
	#[cfg(all(target_os = "linux", feature = "rpm"))]
	async fn ApplyLinuxRpmUpdate(&self, file_path:&Path) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Linux RPM update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] RPM update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"RPM update package not found: {:?}",
				file_path
			)));
		}

		let Installer = std::env::var("LAND_RPM_INSTALLER")
			.unwrap_or_else(|_| "pkexec".to_string());

		match tokio::process::Command::new(&Installer)
			.arg("rpm")
			.arg("-Uvh")
			.arg("--replacepkgs")
			.arg(file_path)
			.output()
			.await
		{
			Ok(Output) if Output.status.success() => {
				dev_log!(
					"update",
					"[UpdateManager] RPM update installed: {:?}",
					file_path
				);

				Ok(())
			},

			Ok(Output) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{} rpm -Uvh' failed: {}; package \
					 remains staged at {:?}",
					Installer,
					String::from_utf8_lossy(&Output.stderr),
					file_path
				);

				Err(AirError::Internal(format!(
					"'{} rpm -Uvh' failed: {}",
					Installer,
					String::from_utf8_lossy(&Output.stderr)
				)))
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{}' is unavailable ({}); package \
					 remains staged at {:?}",
					Installer,
					Error,
					file_path
				);

				Err(AirError::Internal(format!(
					"'{}' is unavailable: {}",
					Installer, Error
				)))
			},
		}
	}

	/// Log a telemetry record; in debug builds also serialize it to the log.
	async fn RecordTelemetry(
		&self,

		operation:&str,

		success:bool,

		duration_ms:u64,

		download_size:Option<u64>,

		error_message:Option<String>,
	) {
		let Channel = Self::ResolveUpdateChannel(
			&self.AppState.GetConfiguration().await.Updates.Channel,
		);

		let telemetry = UpdateTelemetry {
			channel:Channel.AsStr().to_string(),

			current_version:env!("CARGO_PKG_VERSION").to_string(),

			download_size,

			duration_ms,

			error_message,

			event_id:Uuid::new_v4().to_string(),

			operation:operation.to_string(),

			platform:format!(
				"{}/{}",
				self.platform_config.platform, self.platform_config.arch
			),

			success,

			target_version:self
				.update_status
				.read()
				.await
				.available_version
				.clone()
				.unwrap_or_else(|| "unknown".to_string()),

			timestamp:chrono::Utc::now(),
		};

		dev_log!(
			"update",
			"[UpdateManager] Telemetry: {} {} in {}ms - size: {:?}, success: \
			 {}",
			operation,
			if success { "succeeded" } else { "failed" },
			duration_ms,
			download_size.map(|s| self.FormatSize(s as f64)),
			success
		);

		// Send telemetry to analytics service (development builds only)
		// In production builds, telemetry is completely stripped
		#[cfg(debug_assertions)]
		{
			match serde_json::to_string(&telemetry) {
				Ok(telemetry_json) => {
					dev_log!(
						"update",
						"[UpdateManager] Telemetry data: {}",
						telemetry_json
					); // In development, we log telemetry data

					// In a production implementation, this would send to an
					// analytics endpoint
				},

				Err(_) => {
					dev_log!(
						"update",
						"error: [UpdateManager] Failed to serialize telemetry"
					);
				},
			}
		}

		// In production builds, no telemetry is sent at all
		#[cfg(not(debug_assertions))]
		{
			// Telemetry is completely disabled in production builds
			// This ensures user privacy and removes any analytics code
			let _ = &telemetry; // Suppress unused variable warning
		}
	}

	/// Calculate the SHA-256 hex digest of `<data>`.
	fn CalculateSha256(&self, data:&[u8]) -> String {
		// sha2 0.11 dropped `LowerHex` on digest outputs (moved to
		// `hybrid_array::Array`). `hex::encode` restores the old
		// `format!("{:x}", ...)` behaviour byte-for-byte.
		let mut hasher = Sha256::new();

		hasher.update(data);

		hex::encode(hasher.finalize())
	}

	/// Calculate the SHA-512 hex digest of `<data>`.
	fn CalculateSha512(&self, data:&[u8]) -> String {
		use sha2::Sha512;

		let mut hasher = Sha512::new();

		hasher.update(data);

		hex::encode(hasher.finalize())
	}

	/// Calculate the MD5 hex digest of `<data>`.
	fn CalculateMd5(&self, data:&[u8]) -> String {
		format!("{:x}", md5::compute(data))
	}

	/// Calculate the CRC-32 hex digest of `<data>`, zero-padded to 8 digits.
	fn CalculateCrc32(&self, data:&[u8]) -> String {
		format!("{:08x}", crc32fast::hash(data))
	}

	/// Read `<path>` and return its SHA-256 hex digest; for a directory return a
	/// deterministic recursive digest of its entries.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the path or a directory entry cannot
	/// be read.
	async fn CalculateFileChecksum(&self, path:&Path) -> Result<String> {
		let metadata = tokio::fs::metadata(path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read path metadata for checksum: {}",
				e
			))
		})?;

		if metadata.is_dir() {
			return CalculateDirectoryChecksum(path).await;
		}

		let content = tokio::fs::read(path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read file for checksum: {}",
				e
			))
		})?;

		Ok(self.CalculateSha256(&content))
	}

	/// Compare two semantic version strings; returns `-1`, `0` or `1`.
	pub fn CompareVersions(v1:&str, v2:&str) -> i32 {
		let v1_parts:Vec<u32> =
			v1.split('.').filter_map(|s| s.parse().ok()).collect();

		let v2_parts:Vec<u32> =
			v2.split('.').filter_map(|s| s.parse().ok()).collect();

		for (i, part) in v1_parts.iter().enumerate() {
			if i >= v2_parts.len() {
				return 1;
			}

			match part.cmp(&v2_parts[i]) {
				std::cmp::Ordering::Greater => return 1,

				std::cmp::Ordering::Less => return -1,

				std::cmp::Ordering::Equal => continue,
			}
		}

		if v1_parts.len() < v2_parts.len() { -1 } else { 0 }
	}

	/// Clone the current update status.
	pub async fn GetStatus(&self) -> UpdateStatus {
		self.update_status.read().await.clone()
	}

	/// Cancel an active download: mark sessions cancelled, remove partial
	/// temp files and clear the session map. Does not change
	/// `installation_status`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the status is not `Downloading`.
	pub async fn CancelDownload(&self) -> Result<()> {
		if self.update_status.write().await.installation_status
			!= InstallationStatus::Downloading
		{
			return Err(AirError::Internal(
				"No download in progress".to_string(),
			));
		}

		// Set cancellation flag in all active sessions
		{
			let mut Keys:Vec<String> = Vec::new();

			let _ = self.download_sessions.scan::<String, ()>(.., |K, _| {
				Keys.push(K.clone());

				std::ops::ControlFlow::Continue(())
			});

			for Key in Keys {
				self.download_sessions.update(&Key, |_, session| {
					session.cancelled = true;
				});
			}
		}

		// Clean up partial download files
		let mut Paths:Vec<std::path::PathBuf> = Vec::new();

		let _ = self.download_sessions.scan::<String, ()>(.., |_, session| {
			Paths.push(session.temp_path.clone());

			std::ops::ControlFlow::Continue(())
		});

		for temp_path in Paths {
			if temp_path.exists() {
				match tokio::fs::remove_file(&temp_path).await {
					Err(e) => {
						dev_log!(
							"update",
							"warn: [UpdateManager] Failed to remove partial \
							 file: {}",
							e
						);
					},

					Ok(_) => {},
				}

				dev_log!(
					"update",
					"[UpdateManager] Removed partial file: {:?}",
					temp_path
				);
			}
		}

		// Clear all download sessions
		{
			let mut Keys:Vec<String> = Vec::new();

			let _ = self.download_sessions.scan::<String, ()>(.., |K, _| {
				Keys.push(K.clone());

				std::ops::ControlFlow::Continue(())
			});

			for Key in Keys {
				self.download_sessions.remove(&Key);
			}
		}

		dev_log!("update", "[UpdateManager] Download cancelled and cleaned up");

		Ok(())
	}

	/// Return the first incomplete, non-cancelled download session whose URL
	/// matches `download_url`.
	fn ResumableSession(&self, download_url:&str) -> Option<DownloadSession> {
		let mut Sessions:Vec<DownloadSession> = Vec::new();

		let _ = self.download_sessions.scan::<String, ()>(.., |_, session| {
			Sessions.push(session.clone());

			std::ops::ControlFlow::Continue(())
		});

		SelectResumableSession(Sessions.iter(), download_url).cloned()
	}

	/// Resume a paused download by reactivating its matching session (when
	/// present) and delegating to `DownloadUpdate`, which reuses that session
	/// id.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the status is not `Paused`, and
	/// propagates `DownloadUpdate`'s error.
	pub async fn ResumeDownload(&self, update_info:&UpdateInfo) -> Result<()> {
		let Status = self.update_status.write().await;

		if Status.installation_status != InstallationStatus::Paused {
			return Err(AirError::Internal(
				"No paused download to resume".to_string(),
			));
		}

		drop(Status);

		if let Some(session) = self.ResumableSession(&update_info.download_url)
		{
			self.download_sessions.update(&session.session_id, |_, current| {
				current.cancelled = false;
			});

			dev_log!(
				"update",
				"[UpdateManager] Resuming download session {} for {}",
				session.session_id,
				update_info.version
			);
		}

		dev_log!(
			"update",
			"[UpdateManager] Resuming download for version {}",
			update_info.version
		);

		self.DownloadUpdate(update_info).await
	}

	/// Return the current update channel.
	pub async fn GetUpdateChannel(&self) -> UpdateChannel {
		let Channel =
			self.AppState.GetConfiguration().await.Updates.Channel.clone();

		Self::ResolveUpdateChannel(&Channel)
	}

	/// Replace this manager's update channel and persist it through the live
	/// configuration so later reads observe the change.
	pub async fn SetUpdateChannel(&mut self, channel:UpdateChannel) {
		self.update_channel = channel;

		{
			let mut Status = self.update_status.write().await;

			Status.update_channel = channel;
		}

		let mut Updates = std::collections::HashMap::new();

		Updates.insert(
			"channel".to_string(),
			channel.AsStr().to_string(),
		);

		if let Err(e) = self
			.AppState
			.UpdateConfiguration("updates".to_string(), Updates)
			.await
		{
			dev_log!(
				"update",
				"warn: [UpdateManager] Failed to persist update channel: {}",
				e
			);
		}
	}

	/// Recursively copy `<src>` into `<dst>`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when a directory or entry cannot be
	/// read, created or copied.
	async fn CopyDirectoryRecursive(src:&Path, dst:&Path) -> Result<()> {
		let mut entries = tokio::fs::read_dir(src).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read directory {:?}: {}",
				src, e
			))
		})?;

		tokio::fs::create_dir_all(dst).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create directory {:?}: {}",
				dst, e
			))
		})?;

		while let Some(entry) = entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read entry: {}", e))
		})? {
			let file_type = entry.file_type().await.map_err(|e| {
				AirError::FileSystem(format!("Failed to get file type: {}", e))
			})?;

			let src_path = entry.path();

			let dst_path = dst.join(entry.file_name());

			if file_type.is_file() {
				tokio::fs::copy(&src_path, &dst_path).await.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to copy file {:?}: {}",
						src_path, e
					))
				})?;
			} else if file_type.is_dir() {
				Box::pin(Self::CopyDirectoryRecursive(&src_path, &dst_path))
					.await?;
			}
		}

		Ok(())
	}

	/// Copy the downloaded package into a version-specific staging directory
	/// and verify its checksum.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the package is missing or a
	/// directory operation fails, and `AirError::Network` on checksum
	/// mismatch.
	pub async fn StageUpdate(&self, update_info:&UpdateInfo) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Staging update for version {}",
			update_info.version
		);

		let mut status = self.update_status.write().await;

		status.installation_status = InstallationStatus::Staging;

		drop(status);

		let file_path = self
			.cache_directory
			.join(format!("update-{}.bin", update_info.version));

		A!(Guard(
			file_path.exists(),
			AirError::FileSystem(
				"Update file not found. Download first.".to_string()
			)
		));

		// Create version-specific staging directory
		let stage_dir = self
			.LiveStagingDirectory()
			.await?
			.join(&update_info.version);

		tokio::fs::create_dir_all(&stage_dir).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create staging directory: {}",
				e
			))
		})?;

		// Copy update package to staging
		let staged_file = stage_dir.join("update.bin");

		tokio::fs::copy(&file_path, &staged_file).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to stage update package: {}",
				e
			))
		})?;

		// Verify staged package
		self.VerifyChecksum(&staged_file, &update_info.checksum).await?;

		dev_log!(
			"update",
			"[UpdateManager] Update staged successfully in: {:?}",
			stage_dir
		);

		Ok(())
	}

	/// Remove cached files older than seven days, skipping directories.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the cache directory or an entry
	/// cannot be read or removed.
	pub async fn CleanupOldUpdates(&self) -> Result<()> {
		dev_log!("update", "[UpdateManager] Cleaning up old update files");

		let CacheDirectory = self.LiveCacheDirectory().await?;

		let mut entries =
			tokio::fs::read_dir(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read cache directory: {}",
					e
				))
			})?;

		let mut cleaned_count = 0;

		let now = std::time::SystemTime::now();

		while let Some(entry) = entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read directory entry: {}",
				e
			))
		})? {
			let path = entry.path();

			let metadata = entry.metadata().await.map_err(|e| {
				AirError::FileSystem(format!("Failed to get metadata: {}", e))
			})?;

			// Skip directories and recent files (within 7 days)
			if path.is_dir()
				|| metadata.modified().unwrap_or(now)
					> now
						.checked_sub(Duration::from_secs(7 * 24 * 3600))
						.unwrap_or(now)
			{
				continue;
			}

			dev_log!(
				"update",
				"[UpdateManager] Removing old update file: {:?}",
				path
			);

			tokio::fs::remove_file(&path).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to remove {}: {}",
					path.display(),
					e
				))
			})?;

			cleaned_count += 1;
		}

		dev_log!(
			"update",
			"[UpdateManager] Cleaned up {} old update files",
			cleaned_count
		);

		Ok(())
	}

	/// Return the cache directory path.
	pub fn GetCacheDirectory(&self) -> &PathBuf { &self.cache_directory }

	/// Expand and create the live `Downloader.CacheDirectory`.
	pub async fn GetLiveCacheDirectory(&self) -> Result<PathBuf> {
		self.LiveCacheDirectory().await
	}

	/// Expand and create the live `Downloader.CacheDirectory`.
	async fn LiveCacheDirectory(&self) -> Result<PathBuf> {
		let config = self.AppState.GetConfiguration().await.Downloader.clone();

		let CacheDirectory =
			ConfigurationManager::Struct::ExpandPath(&config.CacheDirectory)?;

		if !CacheDirectory.exists() {
			tokio::fs::create_dir_all(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create cache directory {}: {}",
					CacheDirectory.display(),
					e
				))
			})?;
		}

		Ok(CacheDirectory)
	}

	/// Live cache directory with the `staging` child created.
	async fn LiveStagingDirectory(&self) -> Result<PathBuf> {
		let Directory = self.LiveCacheDirectory().await?.join("staging");

		tokio::fs::create_dir_all(&Directory).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create staging directory {}: {}",
				Directory.display(),
				e
			))
		})?;

		Ok(Directory)
	}

	/// Live cache directory with the `backups` child created.
	async fn LiveBackupDirectory(&self) -> Result<PathBuf> {
		let Directory = self.LiveCacheDirectory().await?.join("backups");

		tokio::fs::create_dir_all(&Directory).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create backup directory {}: {}",
				Directory.display(),
				e
			))
		})?;

		Ok(Directory)
	}

	/// Spawn the periodic update-check task and store its handle.
	pub async fn StartBackgroundTasks(&self) -> Result<()> {
		let manager = self.clone();

		let handle = tokio::spawn(async move {
			manager.BackgroundTask().await;
		});

		// Store the handle for later cancellation
		let mut task_handle = self.background_task.lock().await;

		*task_handle = Some(handle);

		dev_log!(
			"update",
			"[UpdateManager] Background update checking started"
		);

		Ok(())
	}

	/// Check for updates on the live `Updates.CheckIntervalHours` schedule,
	/// logging errors and continuing. The configuration is re-read on every
	/// poll (at most once per minute) so enabling/disabling updates or changing
	/// the interval takes effect without a restart.
	async fn BackgroundTask(&self) {
		let mut LastCheck:Option<std::time::Instant> = None;

		let mut LoggedDisabled = false;

		loop {
			let config = self.AppState.GetConfiguration().await.Updates.clone();

			if !config.Enabled {
				if !LoggedDisabled {
					dev_log!(
						"update",
						"[UpdateManager] Background task: Updates are disabled"
					);

					LoggedDisabled = true;
				}

				tokio::time::sleep(Duration::from_secs(60)).await;

				continue;
			}

			LoggedDisabled = false;

			let IntervalSecs = (config.CheckIntervalHours as u64)
				.saturating_mul(3600)
				.max(60);

			let Now = std::time::Instant::now();

			let Due = match LastCheck {
				None => true,

				Some(Last) => {
					Now.duration_since(Last)
						>= Duration::from_secs(IntervalSecs)
				},
			};

			if Due {
				LastCheck = Some(Now);

				dev_log!(
					"update",
					"[UpdateManager] Background task: Checking for updates \
					 every {} hours",
					config.CheckIntervalHours
				);

				dev_log!(
					"update",
					"[UpdateManager] Background task: Checking for updates..."
				);

				// Check for updates
				match self.CheckForUpdates().await {
					Ok(Some(update_info)) => {
						dev_log!(
							"update",
							"[UpdateManager] Background task: Update available: \
							 {}",
							update_info.version
						);
					},

					Ok(None) => {
						dev_log!(
							"update",
							"[UpdateManager] Background task: No updates \
							 available"
						);
					},

					Err(e) => {
						dev_log!(
							"update",
							"error: [UpdateManager] Background task: Update \
							 check failed: {}",
							e
						);
					},
				}
			}

			// Poll at most once per minute so interval or enable changes are
			// observed promptly even when the current interval is hours long.
			let SleepSecs = match LastCheck {
				Some(Last) => {
					let Elapsed = Now.duration_since(Last).as_secs();

					IntervalSecs.saturating_sub(Elapsed).clamp(1, 60)
				},

				None => 1,
			};

			tokio::time::sleep(Duration::from_secs(SleepSecs)).await;
		}
	}

	/// Abort the stored background task handle, if any.
	pub async fn StopBackgroundTasks(&self) {
		dev_log!("update", "[UpdateManager] Stopping background tasks");

		// Cancel the stored task handle if it exists
		let mut task_handle = self.background_task.lock().await;

		match task_handle.take() {
			Some(handle) => {
				handle.abort();

				dev_log!("update", "[UpdateManager] Background task aborted");
			},

			None => {
				dev_log!(
					"update",
					"[UpdateManager] No background task to stop"
				);
			},
		}
	}

	/// Format `<bytes>` with a `/s` suffix (for example `"1.50 MB/s"`).
	fn FormatSize(&self, bytes:f64) -> String {
		const KB:f64 = 1024.0;

		const MB:f64 = KB * 1024.0;

		const GB:f64 = MB * 1024.0;

		if bytes >= GB {
			format!("{:.2} GB/s", bytes / GB)
		} else if bytes >= MB {
			format!("{:.2} MB/s", bytes / MB)
		} else if bytes >= KB {
			format!("{:.2} KB/s", bytes / KB)
		} else {
			format!("{:.0} B/s", bytes)
		}
	}
}

impl Clone for UpdateManager {
	fn clone(&self) -> Self {
		Self {
			AppState:self.AppState.clone(),

			background_task:self.background_task.clone(),

			backup_directory:self.backup_directory.clone(),

			cache_directory:self.cache_directory.clone(),

			download_sessions:self.download_sessions.clone(),

			platform_config:self.platform_config.clone(),

			rollback_history:self.rollback_history.clone(),

			staging_directory:self.staging_directory.clone(),

			update_channel:self.update_channel,

			update_status:self.update_status.clone(),
		}
	}
}

/// Pick the first resumable session for `download_url`: incomplete, not
/// cancelled and matching the URL.
fn SelectResumableSession<'a, I>(
	sessions:I,

	download_url:&str,
) -> Option<&'a DownloadSession>
where
	I: IntoIterator<Item = &'a DownloadSession>, {
	sessions.into_iter().find(|session| {
		!session.complete
			&& !session.cancelled
			&& session.download_url == download_url
	})
}

/// Return a deterministic SHA-256 digest of a directory tree.
///
/// Entries are sorted by file name; each entry contributes its name, a
/// file/directory marker and its content (or child digest), so two identical
/// backups hash identically regardless of directory iteration order. A backup
/// directory (executable + `config/` + `data/`) can therefore be verified by
/// recomputing this digest during rollback.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when a directory entry or file cannot be
/// read.
async fn CalculateDirectoryChecksum(path:&Path) -> Result<String> {
	let mut entries:Vec<(String, PathBuf)> = Vec::new();

	let mut reader = tokio::fs::read_dir(path).await.map_err(|e| {
		AirError::FileSystem(format!(
			"Failed to read directory {:?} for checksum: {}",
			path, e
		))
	})?;

	while let Some(entry) = reader.next_entry().await.map_err(|e| {
		AirError::FileSystem(format!(
			"Failed to read directory entry in {:?} for checksum: {}",
			path, e
		))
	})? {
		entries.push((
			entry.file_name().to_string_lossy().into_owned(),
			entry.path(),
		));
	}

	entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let mut hasher = Sha256::new();

	for (Name, Child) in entries {
		let Metadata = tokio::fs::metadata(&Child).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read metadata for {:?} during checksum: {}",
				Child, e
			))
		})?;

		hasher.update(&b"entry:"[..]);
		hasher.update(Name.as_bytes());
		hasher.update(&b"\0"[..]);

		if Metadata.is_dir() {
			hasher.update(&b"dir:"[..]);

			let ChildDigest =
				Box::pin(CalculateDirectoryChecksum(&Child)).await?;

			hasher.update(ChildDigest.as_bytes());
		} else {
			hasher.update(&b"file:"[..]);

			let Content = tokio::fs::read(&Child).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read {:?} for checksum: {}",
					Child, e
				))
			})?;

			hasher.update(&Content);
		}
	}

	Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn Session(
		id:&str,

		url:&str,

		complete:bool,

		cancelled:bool,
	) -> DownloadSession {
		DownloadSession {
			session_id:id.to_string(),

			download_url:url.to_string(),

			temp_path:PathBuf::from(format!("/tmp/{}", id)),

			downloaded_bytes:10,

			total_bytes:100,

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
}
