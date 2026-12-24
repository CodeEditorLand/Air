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
	async fn VerifySignature(
		&self,

		file_path:&Path,

		signature:&str,
	) -> Result<()> {
		use base64::Engine;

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
