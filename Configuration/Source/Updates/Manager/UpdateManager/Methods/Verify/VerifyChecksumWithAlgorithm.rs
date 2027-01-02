//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify::VerifyChecksumWithAlgorithm: verify a file checksum with the named algorithm (`sha256`, `sha512`, `crc32`, or legacy compatibility `md5`); an unknown name is rejected with `AirError::Configuration`

impl ManagerUpdateManager {
	/// Verify a file checksum with the named algorithm (`sha256`, `sha512`,
	/// `crc32`, or legacy compatibility `md5`); an unknown name is rejected
	/// with `AirError::Configuration`.
	///
	/// `md5` is kept only for upstream update-feed compatibility: an `md5`
	/// entry in `UpdateInfo.checksums` is an additional check. The primary
	/// `UpdateInfo.checksum` is always verified as SHA-256 and every update
	/// also verifies the Ed25519 signature (fail closed) and the platform
	/// code signature; MD5 is never the sole integrity gate.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read,
	/// `AirError::Configuration` for an unknown algorithm and
	/// `AirError::Network` when the digest differs.
	pub(crate) async fn VerifyChecksumWithAlgorithm(
		&self,

		file_path: &Path,

		algorithm: &str,

		expected_checksum: &str,
	) -> Result<()> {
		let content = tokio::fs::read(file_path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read update file for {} checksum: {}",
				algorithm, e
			))
		})?;

		let actual_checksum = match algorithm.to_lowercase().as_str() {
			"sha256" => self.CalculateSHA256(&content),

			"sha512" => self.CalculateSHA512(&content),

			// Upstream update-feed compatibility only; never the sole gate.
			"md5" => self.CalculateMd5(&content),

			"crc32" => self.CalculateCRC32(&content),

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
