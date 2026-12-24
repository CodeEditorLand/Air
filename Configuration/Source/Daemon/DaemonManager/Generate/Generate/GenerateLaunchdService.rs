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
	/// Build a launchd plist labelled with `ServiceName`, running the current
	/// executable with `--daemon --mode=launchd` as `RunAsUser` (or `root`).
	fn GenerateLaunchdService(&self) -> Result<String> {
		let user = self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root");

		Ok(format!(
			include_str!("DaemonManager/Launchd.plist"),
			&self.PlatformInfo.ServiceName,
			std::env::current_exe()
				.map(|p| p.display().to_string())
				.unwrap_or_else(|_| "/usr/local/bin/Air".to_string()),
			user
		))
	}
}
