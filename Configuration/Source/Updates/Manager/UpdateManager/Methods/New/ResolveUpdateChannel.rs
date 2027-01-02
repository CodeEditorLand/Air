//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::ResolveUpdateChannel: map a configured `Updates.Channel` name onto the update channel enum; unknown names fall back to `Stable`

impl ManagerUpdateManager {
	/// Map a configured `Updates.Channel` name onto the update channel enum;
	/// unknown names fall back to `Stable`.
	pub(crate) fn ResolveUpdateChannel(Channel: &str) -> UpdateChannel {
		if Channel == "insiders" {
			UpdateChannel::Insiders
		} else if Channel == "preview" {
			UpdateChannel::Preview
		} else {
			UpdateChannel::Stable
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
