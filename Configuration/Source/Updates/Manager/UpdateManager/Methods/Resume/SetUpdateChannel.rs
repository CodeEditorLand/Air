//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Resume::SetUpdateChannel: replace this manager's update channel and persist it through the live configuration so later reads observe the change

impl ManagerUpdateManager {
	/// Replace this manager's update channel and persist it through the live
	/// configuration so later reads observe the change.
	pub async fn SetUpdateChannel(&mut self, channel: UpdateChannel) {
		self.update_channel = channel;

		{
			let mut Status = self.update_status.write().await;

			Status.update_channel = channel;
		}

		let mut Updates = BBTreeMap::new();

		Updates.insert("channel".to_string(), channel.AsStr().to_string());

		A!(self
		.AppState
		.UpdateConfiguration("updates".to_string(), Updates)
		.await |> Best_Effort(|e| dev_log!(
			"update",

			"warn: [UpdateManager] Failed to persist update channel: {}",

			e
		)));
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeMap;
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
