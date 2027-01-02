//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::ApplyUpdate: apply an update, rolling back to a fresh backup if installation fails

impl ManagerUpdateManager {
	/// Apply an update, rolling back to a fresh backup if installation fails.
	///
	/// Re-verifies checksum, extra checksums and signature (fails closed when a
	/// signature is present and `LAND_UPDATE_PUBLIC_KEY` is unset), verifies
	/// the platform code signature for the host package format through
	/// `Common::Domain::PlatformSignature::Verify::Fn`, creates a backup,
	/// dispatches on the platform package format, and rolls back when the
	/// install step returns an error.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the package or backup is missing,
	/// `AirError::Network` on a checksum mismatch, `AirError::Validation` or
	/// `AirError::Configuration` on verification failure, and
	/// `AirError::Internal` when installation and rollback both fail or the
	/// platform format is unavailable.
	pub async fn ApplyUpdate(&self, update_info: &UpdateInfo) -> Result<()> {
		let Clock = Hosted::Time::System_Clock::New();

		let start_time = Clock.Uptime();

		let current_version = Common::Generated::BuildInfo::Version;

		dev_log!(
			"update",
			"[UpdateManager] Applying update: {} (from {})",
			update_info.version,
			current_version
		);

		let file_path = self
			.LiveCacheDirectory()
			.await?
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

		// Verify the platform code signature before touching the install: an
		// unsigned or mis-signed package fails closed here, before any backup.
		self.VerifyPlatformSignature(&file_path)?;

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
							Clock
								.Uptime()
								.saturating_sub(start_time)
								.as_millis() as u64,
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
							Clock
								.Uptime()
								.saturating_sub(start_time)
								.as_millis() as u64,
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

		let history = self.rollback_history.lock().await;

		let history_json = serde_json::to_string(&*history).map_err(|e| {
			AirError::Internal(format!(
				"Failed to serialize rollback history: {}",
				e
			))
		})?;

		drop(history);

		tokio::fs::write(
			&BackupDirectory.join("rollback_history.json"),
			history_json,
		)
		.await
		.map_err(|e| {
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
			Clock.Uptime().saturating_sub(start_time).as_secs_f64()
		);

		// Record telemetry
		self.RecordTelemetry(
			"install",
			true,
			Clock.Uptime().saturating_sub(start_time).as_millis() as u64,
			Some(update_info.size),
			None,
		)
		.await;

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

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
		Manager::UpdateManager::ManagerUpdateManager,
	},
	dev_log,
};
