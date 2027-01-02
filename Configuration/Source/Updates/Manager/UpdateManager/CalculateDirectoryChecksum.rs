//! # LibraryAir::Updates::Manager::UpdateManager::CalculateDirectoryChecksum: return a deterministic SHA-256 digest of a directory tree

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
pub async fn Fn(path: &Path) -> Result<String> {
	let mut entries: Vec<(String, PathBuf)> = Vec::new();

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

	let mut hasher = Hosted::Digest::Stream::DigestStream::New();

	for (Name, Child) in entries {
		let Metadata = tokio::fs::metadata(&Child).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read metadata for {:?} during checksum: {}",
				Child, e
			))
		})?;

		hasher.Update(&b"entry:"[..]);

		hasher.Update(Name.as_bytes());

		hasher.Update(&b"\0"[..]);

		if Metadata.is_dir() {
			hasher.Update(&b"dir:"[..]);

			hasher.Update(Box::pin(Fn(&Child)).await?.as_bytes());
		} else {
			hasher.Update(&b"file:"[..]);

			hasher.Update(&tokio::fs::read(&Child).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read {:?} for checksum: {}",
					Child, e
				))
			})?);
		}
	}

	Ok(hasher.Finish())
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
	},
	dev_log,
};
