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
use crate::AirError;
use crate::Daemon::DaemonStatus::Struct as DaemonStatus;
use crate::Daemon::Platform::Enum as Platform;
use crate::Daemon::PlatformInfo::Struct as PlatformInfo;
use crate::Result;
use crate::dev_log;
use crate::Daemon::DaemonManager::Struct;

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
