//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::New: create a new update manager with the directories, rollback history and status initialised

impl ManagerUpdateManager {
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
		AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,
	) -> Result<Self> {
		let ConfigurationSnapshot = AppState.GetConfiguration().await;

		// Expand cache directory path
		let cache_directory = ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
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
		let PlatformConfiguration = Self::DetectPlatform();

		let PlatformConfigClone = PlatformConfiguration.clone();

		// Determine update channel from configuration
		let update_channel = Self::ResolveUpdateChannel(
			&(&ConfigurationSnapshot.Updates).Channel,
		);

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
				RollbackHistory { max_versions: 5, versions: Vec::new() }
			})
		} else {
			RollbackHistory { max_versions: 5, versions: Vec::new() }
		};

		let manager = Self {
			AppState,

			background_task: Arc::new(Mutex::new(None)),

			backup_directory,

			cache_directory,

			download_sessions: Arc::new(BBTreeMap::new()),

			platform_config: PlatformConfigClone,

			rollback_history: Arc::new(Mutex::new(rollback_history)),

			staging_directory,

			update_channel,

			update_status: Arc::new(RwLock::new(UpdateStatus {
				available_version: None,
				current_version: Common::Generated::BuildInfo::Version
					.to_string(),
				download_progress: None,
				download_speed: None,
				eta_seconds: None,
				installation_status: InstallationStatus::NotStarted,
				last_check: None,
				last_error: None,
				release_notes: None,
				requires_restart: true,
				update_available: false,
				update_channel,
				update_size: None,
			})),
		};

		// Initialize service status
		manager
			.AppState
			.UpdateServiceStatus(
				"updates",

				crate::ApplicationState::ServiceStatus::ApplicationStateServiceStatus::Running,
			)
			.await
			.map_err(|e| AirError::Internal(e.to_string()))?;

		dev_log!(
			"update",
			"[UpdateManager] Update service initialized for platform: {}/{}",
			PlatformConfiguration.platform,
			PlatformConfiguration.arch
		);

		Ok(manager)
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
