impl Struct {
	/// Spawn the periodic update-check task and store its handle.
	pub async fn StartBackgroundTasks(&self) -> Result<()> {
		let manager = self.clone();

		let handle = Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
			manager.BackgroundTask().await;
		}).expect("Hosted::Execution spawn requires a Tokio runtime");

		// Store the handle for later cancellation
		let mut task_handle = self.background_task.lock().await;

		*task_handle = Some(handle);

		dev_log!(
			"update",
			"[UpdateManager] Background update checking started"
		);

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
