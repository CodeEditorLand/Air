impl Struct {

	/// Build `PlatformInfo` with the detected platform, service name
	/// `Air-daemon` and the `USER` or `USERNAME` environment value.
	pub fn DetectPlatformInfo() -> PlatformInfo {
		let platform = Self::DetectPlatform();

		// Get current user
		let RunAsUser = std::env::var("USER")
			.ok()
			.or_else(|| std::env::var("USERNAME").ok());

		PlatformInfo {
			Platform:platform,

			RunAsUser,

			ServiceName:"Air-daemon".to_string(),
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

use sha2::{Digest, Sha256};

use crate::{
	AirError,
	Daemon::{
		DaemonManager::Struct,
		DaemonStatus::Struct as DaemonStatus,
		Platform::Enum as Platform,
		PlatformInfo::Struct as PlatformInfo,
	},
	Result,
	dev_log,
};
