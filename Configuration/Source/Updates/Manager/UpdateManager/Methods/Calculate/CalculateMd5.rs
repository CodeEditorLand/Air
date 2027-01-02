//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Calculate::CalculateMd5: calculate the legacy MD5 hex digest of `<data>`

impl ManagerUpdateManager {
	/// Calculate the legacy MD5 hex digest of `<data>`.
	///
	/// Upstream update-feed compatibility only: `VerifyChecksumWithAlgorithm`
	/// calls this for an optional `md5` entry in `UpdateInfo.checksums`. The
	/// primary `UpdateInfo.checksum` is always verified as SHA-256 and the
	/// update also verifies the Ed25519 and platform code signatures.
	pub(crate) fn CalculateMd5(&self, data: &[u8]) -> String {
		format!("{:x}", md5::compute(data))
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
