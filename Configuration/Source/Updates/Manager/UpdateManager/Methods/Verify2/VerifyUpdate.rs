//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify2::VerifyUpdate: verify an update file: return `Ok(false)` when missing or empty, else check the optional checksum, size and Ed25519 signature plus the platform code signature

impl ManagerUpdateManager {
	/// Verify an update file: returns `Ok(false)` when the file is missing or
	/// empty, otherwise checks the optional `UpdateInfo` checksum(s), size and
	/// Ed25519 signature, and always verifies the platform code signature for
	/// the host package format through
	/// `Common::Domain::PlatformSignature::Verify::Fn`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when metadata cannot be read,
	/// `AirError::Configuration` when the checksum or size differs,
	/// `AirError::Network` from an additional-checksum mismatch, and
	/// `AirError::Validation` when the Ed25519 signature or the platform code
	/// signature does not verify.
	pub async fn VerifyUpdate(
		&self,

		file_path: &str,

		update_info: Option<&UpdateInfo>,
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

					if !actual_checksum
						.eq_ignore_ascii_case(info.checksum.trim())
					{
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

		// The platform code signature is required even when the manifest
		// carries no `UpdateInfo`: Windows Authenticode, macOS
		// Gatekeeper/pkgutil, or on Linux a detached `.asc`/`.sig` beside the
		// package (fail closed).
		self.VerifyPlatformSignature(&path)?;

		Ok(true)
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
