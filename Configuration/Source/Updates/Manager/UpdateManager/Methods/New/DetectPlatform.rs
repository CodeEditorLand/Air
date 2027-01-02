//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::DetectPlatform: detect the current platform and configure platform-specific settings

impl ManagerUpdateManager {
	/// Detect the current platform and configure platform-specific settings.
	pub(in crate::Updates) fn DetectPlatform() -> PlatformConfiguration {
		let platform = match Hosted::Platform::OS::Const {
			"windows" => "windows",

			"macos" => "macos",

			"linux" => "linux",

			_ => "unknown",
		};

		let arch = match Hosted::Platform::Arch::Const {
			"x86_64" => "x64",

			"aarch64" => "arm64",

			"x86" => "ia32",

			_ => "unknown",
		};

		let package_format = match (platform, arch) {
			("windows", _) => PackageFormat::WindowsExe,

			("macos", _) => PackageFormat::MacOSDmg,

			("linux", "x64") => PackageFormat::LinuxAppImage,

			("linux", "") => PackageFormat::LinuxAppImage,

			_ => PackageFormat::LinuxAppImage,
		};

		PlatformConfiguration {
			arch: arch.to_string(),

			package_format,

			platform: platform.to_string(),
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
