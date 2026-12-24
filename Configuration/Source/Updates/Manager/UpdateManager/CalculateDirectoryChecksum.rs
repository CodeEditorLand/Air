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
async fn Fn(path:&Path) -> Result<String> {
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

			let ChildDigest =
				Box::pin(CalculateDirectoryChecksum(&Child)).await?;

			hasher.update(ChildDigest.as_bytes());
		} else {
			hasher.update(&b"file:"[..]);

			let Content = tokio::fs::read(&Child).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read {:?} for checksum: {}",
					Child, e
				))
			})?;

			hasher.update(&Content);
		}
	}

	Ok(hex::encode(hasher.finalize()))
}
