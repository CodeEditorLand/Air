impl Clone for Struct {

	fn clone(&self) -> Self {
		Self {
			AppState:self.AppState.clone(),

			background_task:self.background_task.clone(),

			backup_directory:self.backup_directory.clone(),

			cache_directory:self.cache_directory.clone(),

			download_sessions:self.download_sessions.clone(),

			platform_config:self.platform_config.clone(),

			rollback_history:self.rollback_history.clone(),

			staging_directory:self.staging_directory.clone(),

			update_channel:self.update_channel,

			update_status:self.update_status.clone(),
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
		Manager::UpdateManager::{Struct as UpdateManager, Struct},
	},
	dev_log,
};
