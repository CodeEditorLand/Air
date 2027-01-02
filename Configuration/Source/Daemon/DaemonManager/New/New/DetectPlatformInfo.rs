//! # LibraryAir::Daemon::DaemonManager::New::New::DetectPlatformInfo: build `PlatformInfo` with the detected platform, service name `Air-daemon` and the `USER` or `USERNAME` environment value

impl DaemonDaemonManager {
	/// Build `PlatformInfo` with the detected platform, service name
	/// `Air-daemon` and the `USER` or `USERNAME` environment value.
	pub fn DetectPlatformInfo() -> PlatformInfo {
		let platform = Self::DetectPlatform();

		// Get current user
		let RunAsUser = Hosted::Environment::Read::String("USER")
			.or_else(|| Hosted::Environment::Read::String("USERNAME"));

		PlatformInfo {
			Platform: platform,

			RunAsUser,

			ServiceName: "Air-daemon".to_string(),
		}
	}
}

use std::{
	fs,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use tokio::sync::Mutex;

use crate::{
	AirError,
	Daemon::{
		DaemonManager::DaemonDaemonManager,
		DaemonStatus::DaemonDaemonStatus as DaemonStatus,
		Platform::DaemonPlatformEnum as Platform,
		PlatformInfo::DaemonPlatformInfo as PlatformInfo,
	},
	Result,
	dev_log,
};
