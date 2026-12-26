impl Struct {

	/// Abort the stored background task handle, if any.
	pub async fn StopBackgroundTasks(&self) {
		dev_log!("update", "[UpdateManager] Stopping background tasks");

		// Cancel the stored task handle if it exists
		let mut task_handle = self.background_task.lock().await;

		match task_handle.take() {
			Some(handle) => {
				handle.abort();

				dev_log!("update", "[UpdateManager] Background task aborted");
			},

			None => {
				dev_log!(
					"update",

					"[UpdateManager] No background task to stop"
				);
			},
		}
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
