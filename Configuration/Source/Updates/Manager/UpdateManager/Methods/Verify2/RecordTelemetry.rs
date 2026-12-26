impl Struct {

	/// Log a telemetry record; in debug builds also serialize it to the log.
	pub(crate) async fn RecordTelemetry(
		&self,

		operation:&str,

		success:bool,

		duration_ms:u64,

		download_size:Option<u64>,

		error_message:Option<String>,
	) {
		let Channel = Self::ResolveUpdateChannel(
			&self.AppState.GetConfiguration().await.Updates.Channel,
		);

		let telemetry = UpdateTelemetry {
			channel:Channel.AsStr().to_string(),

			current_version:env!("CARGO_PKG_VERSION").to_string(),

			download_size,

			duration_ms,

			error_message,

			event_id:Uuid::new_v4().to_string(),

			operation:operation.to_string(),

			platform:format!(
				"{}/{}",

				self.platform_config.platform, self.platform_config.arch
			),

			success,

			target_version:self
				.update_status
				.read()
				.await
				.available_version
				.clone()
				.unwrap_or_else(|| "unknown".to_string()),

			timestamp:chrono::Utc::now(),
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
