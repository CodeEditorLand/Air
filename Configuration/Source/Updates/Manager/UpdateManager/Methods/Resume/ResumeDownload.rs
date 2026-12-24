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
