//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Calculate::ResumableSession: return the first incomplete, non-cancelled download session whose URL matches `download_url`

impl ManagerUpdateManager {
	/// Return the first incomplete, non-cancelled download session whose URL
	/// matches `download_url`.
	pub(in crate::Updates) fn ResumableSession(
		&self,

		download_url: &str,
	) -> Option<DownloadSession> {
		let mut Sessions: Vec<DownloadSession> = Vec::new();

		let _ = self.download_sessions.scan::<String, ()>(.., |_, session| {
			Sessions.push(session.clone());

			std::ops::ControlFlow::Continue(())
		});

		SelectResumableSession(Sessions.iter(), download_url).cloned()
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
		Manager::UpdateManager::{
			ManagerUpdateManager,
			SelectResumableSession::Fn as SelectResumableSession,
		},
	},
	dev_log,
};
