//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify::RollbackToVersion: roll back to `<version>` by finding its entry in the rollback history

impl ManagerUpdateManager {
	/// Roll back to `<version>` by finding its entry in the rollback history.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when no backup exists for `<version>`
	/// and propagates `RollbackToBackup`'s error.
	pub async fn RollbackToVersion(&self, version: &str) -> Result<()> {
		let history = self.rollback_history.lock().await;

		let backup_info = history
			.versions
			.iter()
			.find(|state| state.version == version)
			.ok_or_else(|| {
				AirError::FileSystem(format!(
					"No backup found for version {}",
					version
				))
			})?;

		let info = backup_info.clone();

		drop(history);

		self.RollbackToBackup(&info).await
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
