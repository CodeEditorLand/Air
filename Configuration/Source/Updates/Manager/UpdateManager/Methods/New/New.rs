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
	/// Create a new update manager with the directories, rollback history and
	/// status initialised.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the cache path cannot be expanded
	/// or a directory cannot be created, `AirError::FileSystem` when rollback
	/// history cannot be read, and `AirError::Internal` when the service status
	/// cannot be updated.
	pub async fn new(
		AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,
	) -> Result<Self> {
		let ConfigurationSnapshot = AppState.GetConfiguration().await;

		let config = &ConfigurationSnapshot.Updates;

		// Expand cache directory path
		let cache_directory = ConfigurationManager::Struct::ExpandPath(
			&ConfigurationSnapshot.Downloader.CacheDirectory,
		)?;

		// Create cache directory if it doesn't exist
		A!(Configuration(
			tokio::fs::create_dir_all(&cache_directory).await,
			"Failed to create cache directory"
		))?;

		// Create staging directory for pre-installation verification
		let staging_directory = cache_directory.join("staging");

		A!(Configuration(
			tokio::fs::create_dir_all(&staging_directory).await,
			"Failed to create staging directory"
		))?;

		// Create backup directory for rollback
		let backup_directory = cache_directory.join("backups");

		A!(Configuration(
			tokio::fs::create_dir_all(&backup_directory).await,
			"Failed to create backup directory"
		))?;

		// Determine platform-specific configuration
		let PlatformConfig = Self::DetectPlatform();

		let PlatformConfigClone = PlatformConfig.clone();

		// Determine update channel from configuration
		let update_channel = Self::ResolveUpdateChannel(&config.Channel);

		// Load or create rollback history
		let rollback_history_path =
			backup_directory.join("rollback_history.json");

		let rollback_history = if rollback_history_path.exists() {
			serde_json::from_str(
				&tokio::fs::read_to_string(&rollback_history_path)
					.await
					.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to read rollback history: {}",
							e
						))
					})?,
			)
			.unwrap_or_else(|_| {
				RollbackHistory { max_versions:5, versions:Vec::new() }
			})
		} else {
			RollbackHistory { max_versions:5, versions:Vec::new() }
		};

		let manager = Self {
			AppState,

			background_task:Arc::new(Mutex::new(None)),

			backup_directory,

			cache_directory,

			download_sessions:Arc::new(BBTreeMap::new()),

			platform_config:PlatformConfigClone,

			rollback_history:Arc::new(Mutex::new(rollback_history)),

			staging_directory,

			update_channel,

			update_status:Arc::new(RwLock::new(UpdateStatus {
				available_version:None,
				current_version:env!("CARGO_PKG_VERSION").to_string(),
				download_progress:None,
				download_speed:None,
				eta_seconds:None,
				installation_status:InstallationStatus::NotStarted,
				last_check:None,
				last_error:None,
				release_notes:None,
				requires_restart:true,
				update_available:false,
				update_channel,
				update_size:None,
			})),
		};

		// Initialize service status
		manager
			.AppState
			.UpdateServiceStatus(
				"updates",
				crate::ApplicationState::ServiceStatus::Enum::Running,
			)
			.await
			.map_err(|e| AirError::Internal(e.to_string()))?;

		dev_log!(
			"update",
			"[UpdateManager] Update service initialized for platform: {}/{}",
			PlatformConfig.platform,
			PlatformConfig.arch
		);

		Ok(manager)
	}
}
