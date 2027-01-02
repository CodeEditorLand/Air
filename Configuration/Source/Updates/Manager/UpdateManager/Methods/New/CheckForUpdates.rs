//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::CheckForUpdates: check for available updates from the configured update server

impl ManagerUpdateManager {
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

		let Clock = Hosted::Time::System_Clock::New();

		let start_time = Clock.Uptime();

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
				Clock.Uptime().saturating_sub(start_time).as_millis() as u64,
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
						let current_version =
							Common::Generated::BuildInfo::Version;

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
					Clock.Uptime().saturating_sub(start_time).as_millis()
						as u64,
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
					Clock.Uptime().saturating_sub(start_time).as_millis()
						as u64,
					None,
					None,
				)
				.await;
			},
		}

		Ok(update_info)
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
		Manager::UpdateManager::{
			ManagerUpdateManager,
			ManagerUpdateManager as UpdateManager,
		},
	},
	dev_log,
};
