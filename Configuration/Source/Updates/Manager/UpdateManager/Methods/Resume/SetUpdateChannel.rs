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
use crate::Updates::Manager::UpdateManager::Struct;

impl Struct {
	/// Replace this manager's update channel and persist it through the live
	/// configuration so later reads observe the change.
	pub async fn SetUpdateChannel(&mut self, channel:UpdateChannel) {
		self.update_channel = channel;

		{
			let mut Status = self.update_status.write().await;

			Status.update_channel = channel;
		}

		let mut Updates = std::collections::HashMap::new();

		Updates.insert("channel".to_string(), channel.AsStr().to_string());

		if let Err(e) = self
			.AppState
			.UpdateConfiguration("updates".to_string(), Updates)
			.await
		{
			dev_log!(
				"update",
				"warn: [UpdateManager] Failed to persist update channel: {}",
				e
			);
		}
	}
}
