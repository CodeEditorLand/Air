//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Calculate::CancelDownload: cancel an active download: mark sessions cancelled, remove partial temp files and clear the session map

impl ManagerUpdateManager {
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
			let mut Keys: Vec<String> = Vec::new();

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
		let mut Paths: Vec<std::path::PathBuf> = Vec::new();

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
			let mut Keys: Vec<String> = Vec::new();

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
