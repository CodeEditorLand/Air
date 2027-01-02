//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Calculate::CalculateFileChecksum: read `<path>` and return its SHA-256 hex digest; for a directory return a deterministic recursive digest of its entries

impl ManagerUpdateManager {
	/// Read `<path>` and return its SHA-256 hex digest; for a directory return
	/// a deterministic recursive digest of its entries.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the path or a directory entry cannot
	/// be read.
	pub(crate) async fn CalculateFileChecksum(
		&self,

		path: &Path,
	) -> Result<String> {
		let metadata = tokio::fs::metadata(path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read path metadata for checksum: {}",
				e
			))
		})?;

		if metadata.is_dir() {
			return CalculateDirectoryChecksum(path).await;
		}

		let content = tokio::fs::read(path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read file for checksum: {}",
				e
			))
		})?;

		Ok(self.CalculateSHA256(&content))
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
		Manager::UpdateManager::{
			CalculateDirectoryChecksum::Fn as CalculateDirectoryChecksum,
			ManagerUpdateManager,
		},
	},
	dev_log,
};
