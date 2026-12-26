impl Struct {

	/// Verify a file's SHA-256 checksum, case-insensitively against
	/// `<expected_checksum>`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read and
	/// `AirError::Network` when the digest differs.
	pub(crate) async fn VerifyChecksum(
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
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfig::PlatformConfig,
			PlatformMetadata::Struct as PlatformMetadata,
			UpdateChannel::Enum as UpdateChannel,
			UpdateInfo::Struct as UpdateInfo,
			UpdateStatus::Struct as UpdateStatus,
			UpdateTelemetry::Struct as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::Enum as InstallationStatus,
			RollbackHistory::Struct as RollbackHistory,
			RollbackState::Struct as RollbackState,
		},
		Manager::UpdateManager::Struct,
	},
	dev_log,
};
