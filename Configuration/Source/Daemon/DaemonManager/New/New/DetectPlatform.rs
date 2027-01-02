//! # LibraryAir::Daemon::DaemonManager::New::New::DetectPlatform: map `cfg!(target_os)` onto the `Platform` variants

impl DaemonDaemonManager {
	/// Map `cfg!(target_os)` onto the `Platform` variants.
	pub fn DetectPlatform() -> Platform {
		match Hosted::Platform::OS::Const {
			"linux" => Platform::Linux,

			"macos" => Platform::MacOS,

			"windows" => Platform::Windows,

			_ => Platform::Unknown,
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
