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
