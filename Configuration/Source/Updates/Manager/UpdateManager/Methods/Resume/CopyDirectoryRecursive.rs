impl Struct {

	/// Recursively copy `<src>` into `<dst>`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when a directory or entry cannot be
	/// read, created or copied.
	pub(crate) async fn CopyDirectoryRecursive(
		src:&Path,

		dst:&Path,
	) -> Result<()> {
		let mut entries = tokio::fs::read_dir(src).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read directory {:?}: {}",

				src, e
			))
		})?;

		tokio::fs::create_dir_all(dst).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create directory {:?}: {}",

				dst, e
			))
		})?;

		while let Some(entry) = entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read entry: {}", e))
		})? {
			let file_type = entry.file_type().await.map_err(|e| {
				AirError::FileSystem(format!("Failed to get file type: {}", e))
			})?;

			let src_path = entry.path();

			let dst_path = dst.join(entry.file_name());

			if file_type.is_file() {
				tokio::fs::copy(&src_path, &dst_path).await.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to copy file {:?}: {}",

						src_path, e
					))
				})?;
			} else if file_type.is_dir() {
				Box::pin(Self::CopyDirectoryRecursive(&src_path, &dst_path))
					.await?;
			}
		}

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
