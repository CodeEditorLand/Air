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
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::dev_log;
use crate::Updates::Lifecycle::DownloadSession::DownloadSession;
use crate::Updates::Lifecycle::InstallationStatus::Enum as InstallationStatus;
use crate::Updates::Contract::PackageFormat::PackageFormat;
use crate::Updates::Contract::PlatformConfig::PlatformConfig;
use crate::Updates::Contract::PlatformMetadata::Struct as PlatformMetadata;
use crate::Updates::Lifecycle::RollbackHistory::Struct as RollbackHistory;
use crate::Updates::Lifecycle::RollbackState::Struct as RollbackState;
use crate::Updates::Contract::UpdateChannel::Enum as UpdateChannel;
use crate::Updates::Contract::UpdateInfo::Struct as UpdateInfo;
use crate::Updates::Contract::UpdateStatus::Struct as UpdateStatus;
use crate::Updates::Contract::UpdateTelemetry::Struct as UpdateTelemetry;
use crate::Updates::Manager::UpdateManager::Struct;

impl Struct {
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
}
