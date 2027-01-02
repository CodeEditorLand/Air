//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::VerifyChecksum: verify a file's SHA-256 checksum, case-insensitively against `<expected_checksum>`

impl ManagerUpdateManager {
	/// Verify a file's SHA-256 checksum, case-insensitively against
	/// `<expected_checksum>`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read and
	/// `AirError::Network` when the digest differs.
	pub(crate) async fn VerifyChecksum(
		&self,

		file_path: &Path,

		expected_checksum: &str,
	) -> Result<()> {
		let content = tokio::fs::read(file_path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read update file for checksum: {}",
				e
			))
		})?;

		let actual_checksum = self.CalculateSHA256(&content);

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
