//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Resume::CopyDirectoryRecursive: recursively copy `<src>` into `<dst>`

impl ManagerUpdateManager {
	/// Recursively copy `<src>` into `<dst>`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when a directory or entry cannot be
	/// read, created or copied.
	pub(crate) async fn CopyDirectoryRecursive(
		src: &Path,

		dst: &Path,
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
