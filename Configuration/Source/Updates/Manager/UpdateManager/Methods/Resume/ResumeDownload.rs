impl Struct {

	/// Resume a paused download by reactivating its matching session (when
	/// present) and delegating to `DownloadUpdate`, which reuses that session
	/// id.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the status is not `Paused`, and
	/// propagates `DownloadUpdate`'s error.
	pub async fn ResumeDownload(&self, update_info:&UpdateInfo) -> Result<()> {
		let Status = self.update_status.write().await;

		if Status.installation_status != InstallationStatus::Paused {
			return Err(AirError::Internal(
				"No paused download to resume".to_string(),
			));
		}

		drop(Status);

		if let Some(session) = self.ResumableSession(&update_info.download_url)

		{
			self.download_sessions.update(&session.session_id, |_, current| {
				current.cancelled = false;
			});

			dev_log!(
				"update",

				"[UpdateManager] Resuming download session {} for {}",

				session.session_id,

				update_info.version
			);
		}

		dev_log!(
			"update",

			"[UpdateManager] Resuming download for version {}",

			update_info.version
		);

		self.DownloadUpdate(update_info).await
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
