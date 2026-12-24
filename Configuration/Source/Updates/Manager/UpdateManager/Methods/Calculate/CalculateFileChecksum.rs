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
use crate::Updates::Manager::UpdateManager::CalculateDirectoryChecksum::Fn as CalculateDirectoryChecksum;
use crate::Updates::Manager::UpdateManager::Struct;

impl Struct {
	/// Read `<path>` and return its SHA-256 hex digest; for a directory return
	/// a deterministic recursive digest of its entries.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the path or a directory entry cannot
	/// be read.
	async fn CalculateFileChecksum(&self, path:&Path) -> Result<String> {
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

		Ok(self.CalculateSha256(&content))
	}
}
