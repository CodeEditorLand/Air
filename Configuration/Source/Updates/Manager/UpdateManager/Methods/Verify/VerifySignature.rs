impl Struct {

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
	pub(crate) async fn VerifySignature(
		&self,

		file_path:&Path,

		signature:&str,
	) -> Result<()> {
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

		use base64::Engine;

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
