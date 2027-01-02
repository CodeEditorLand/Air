//! # LibraryAir::Updates::Manager::UpdateManager::SelectResumableSession: pick the first resumable session for `download_url`: incomplete, not cancelled and matching the URL

/// Pick the first resumable session for `download_url`: incomplete, not
/// cancelled and matching the URL.
pub(in crate::Updates) fn Fn<'a, I>(
	sessions: I,

	download_url: &str,
) -> Option<&'a DownloadSession>
where
	I: IntoIterator<Item = &'a DownloadSession>, {
	sessions.into_iter().find(|session| {
		!session.complete
			&& !session.cancelled
			&& session.download_url == download_url
	})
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
	},
	dev_log,
};
