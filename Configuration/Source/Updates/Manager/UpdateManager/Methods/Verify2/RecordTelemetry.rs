//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify2::RecordTelemetry: log a telemetry record; in debug builds also serialize it to the log

impl ManagerUpdateManager {
	/// Log a telemetry record; in debug builds also serialize it to the log.
	pub(crate) async fn RecordTelemetry(
		&self,

		operation: &str,

		success: bool,

		duration_ms: u64,

		download_size: Option<u64>,

		error_message: Option<String>,
	) {
		let Channel = Self::ResolveUpdateChannel(
			&self.AppState.GetConfiguration().await.Updates.Channel,
		);

		let telemetry = UpdateTelemetry {
			channel: Channel.AsStr().to_string(),

			current_version: Common::Generated::BuildInfo::Version.to_string(),

			download_size,

			duration_ms,

			error_message,

			event_id: Hosted::Identity::UUID::Mint(),

			operation: operation.to_string(),

			platform: format!(
				"{}/{}",
				self.platform_config.platform, self.platform_config.arch
			),

			success,

			target_version: self
				.update_status
				.read()
				.await
				.available_version
				.clone()
				.unwrap_or_else(|| "unknown".to_string()),

			timestamp: chrono::Utc::now(),
		};

		dev_log!(
			"update",
			"[UpdateManager] Telemetry: {} {} in {}ms - size: {:?}, success: \
			 {}",
			operation,
			if success { "succeeded" } else { "failed" },
			duration_ms,
			download_size.map(|s| self.FormatSize(s as f64)),
			success
		);

		// Send telemetry to analytics service (development builds only)
		// In production builds, telemetry is completely stripped
		#[cfg(debug_assertions)]
		{
			match serde_json::to_string(&telemetry) {
				Ok(telemetry_json) => {
					dev_log!(
						"update",
						"[UpdateManager] Telemetry data: {}",
						telemetry_json
					); // In development, we log telemetry data

					// In a production implementation, this would send to an
					// analytics endpoint
				},

				Err(_) => {
					dev_log!(
						"update",
						"error: [UpdateManager] Failed to serialize telemetry"
					);
				},
			}
		}

		// In production builds, no telemetry is sent at all
		#[cfg(not(debug_assertions))]
		{
			// Telemetry is completely disabled in production builds
			// This ensures user privacy and removes any analytics code
			let _ = &telemetry; // Suppress unused variable warning
		}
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
