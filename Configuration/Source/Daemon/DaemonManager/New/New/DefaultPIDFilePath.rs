//! # LibraryAir::Daemon::DaemonManager::New::New::DefaultPIDFilePath: return the platform default PID path: `/var/run/Air.pid` on Linux, `<temp_dir>/Air/Air.pid` on macOS, `C:\ProgramData\Air\Air.pid` on Windows and `./Air.pid` otherwise

impl DaemonDaemonManager {
	/// Return the platform default PID path: `/var/run/Air.pid` on Linux,
	/// `<temp_dir>/Air/Air.pid` on macOS, `C:\ProgramData\Air\Air.pid` on
	/// Windows and `./Air.pid` otherwise.
	pub fn DefaultPIDFilePath() -> PathBuf {
		match Self::DetectPlatform() {
			Platform::Linux => PathBuf::from("/var/run/Air.pid"),

			// Dedicated subdir of the per-user temp dir so AcquireLock's
			// `chmod 0o700` on the parent succeeds; chmodding a shared
			// directory such as /tmp fails with EPERM.
			Platform::MacOS => std::env::temp_dir().join("Air").join("Air.pid"),

			Platform::Windows => PathBuf::from("C:\\ProgramData\\Air\\Air.pid"),

			Platform::Unknown => PathBuf::from("./Air.pid"),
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
