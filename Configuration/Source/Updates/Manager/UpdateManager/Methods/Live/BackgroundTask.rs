impl Struct {

	/// Check for updates on the live `Updates.CheckIntervalHours` schedule,
	/// logging errors and continuing. The configuration is re-read on every
	/// poll (at most once per minute) so enabling/disabling updates or changing
	/// the interval takes effect without a restart.
	pub(crate) async fn BackgroundTask(&self) {
		let mut LastCheck:Option<std::time::Instant> = None;

		let mut LoggedDisabled = false;

		loop {
			let config = self.AppState.GetConfiguration().await.Updates.clone();

			if !config.Enabled {
				if !LoggedDisabled {
					dev_log!(
						"update",

						"[UpdateManager] Background task: Updates are disabled"
					);

					LoggedDisabled = true;
				}

				tokio::time::sleep(Duration::from_secs(60)).await;

				continue;
			}

			LoggedDisabled = false;

			let IntervalSecs =
				(config.CheckIntervalHours as u64).saturating_mul(3600).max(60);

			let Now = std::time::Instant::now();

			let Due = match LastCheck {
				None => true,

				Some(Last) => {
					Now.duration_since(Last)

						>= Duration::from_secs(IntervalSecs)
				},
			};

			if Due {
				LastCheck = Some(Now);

				dev_log!(
					"update",

					"[UpdateManager] Background task: Checking for updates \
					 every {} hours",
					config.CheckIntervalHours
				);

				dev_log!(
					"update",

					"[UpdateManager] Background task: Checking for updates..."
				);

				// Check for updates
				match self.CheckForUpdates().await {
					Ok(Some(update_info)) => {
						dev_log!(
							"update",

							"[UpdateManager] Background task: Update available: \
							 {}",
							update_info.version
						);
					},

					Ok(None) => {
						dev_log!(
							"update",

							"[UpdateManager] Background task: No updates \
							 available"
						);
					},

					Err(e) => {
						dev_log!(
							"update",

							"error: [UpdateManager] Background task: Update \
							 check failed: {}",
							e
						);
					},
				}
			}

			// Poll at most once per minute so interval or enable changes are
			// observed promptly even when the current interval is hours long.
			let SleepSecs = match LastCheck {
				Some(Last) => {
					IntervalSecs
						.saturating_sub(Now.duration_since(Last).as_secs())
						.clamp(1, 60)
				},

				None => 1,
			};

			tokio::time::sleep(Duration::from_secs(SleepSecs)).await;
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
