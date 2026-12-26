/// Return a deterministic SHA-256 digest of a directory tree.
///
/// Entries are sorted by file name; each entry contributes its name, a
/// file/directory marker and its content (or child digest), so two identical
/// backups hash identically regardless of directory iteration order. A backup
/// directory (executable + `config/` + `data/`) can therefore be verified by
/// recomputing this digest during rollback.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when a directory entry or file cannot be
/// read.
pub async fn Fn(path:&Path) -> Result<String> {

	let mut entries:Vec<(String, PathBuf)> = Vec::new();

	let mut reader = tokio::fs::read_dir(path).await.map_err(|e| {
		AirError::FileSystem(format!(
			"Failed to read directory {:?} for checksum: {}",

			path, e
		))
	})?;

	while let Some(entry) = reader.next_entry().await.map_err(|e| {
		AirError::FileSystem(format!(
			"Failed to read directory entry in {:?} for checksum: {}",

			path, e
		))
	})? {
		entries.push((
			entry.file_name().to_string_lossy().into_owned(),

			entry.path(),
		));
	}

	entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let mut hasher = Sha256::new();

	for (Name, Child) in entries {
		let Metadata = tokio::fs::metadata(&Child).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read metadata for {:?} during checksum: {}",

				Child, e
			))
		})?;

		hasher.update(&b"entry:"[..]);

		hasher.update(Name.as_bytes());

		hasher.update(&b"\0"[..]);

		if Metadata.is_dir() {
			hasher.update(&b"dir:"[..]);

			hasher.update(Box::pin(Fn(&Child)).await?.as_bytes());
		} else {
			hasher.update(&b"file:"[..]);

			hasher.update(&tokio::fs::read(&Child).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read {:?} for checksum: {}",

					Child, e
				))
			})?);
		}
	}

	Ok(hex::encode(hasher.finalize()))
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
	},
	dev_log,
};
