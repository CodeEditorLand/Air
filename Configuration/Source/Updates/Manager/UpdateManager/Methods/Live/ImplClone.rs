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
use crate::Updates::Manager::UpdateManager::Struct as UpdateManager;
use crate::Updates::Manager::UpdateManager::Struct;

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
