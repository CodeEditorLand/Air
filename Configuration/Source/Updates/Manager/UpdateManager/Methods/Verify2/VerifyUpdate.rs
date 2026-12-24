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
}
