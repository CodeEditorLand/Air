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
	/// Check whether `pid` names a live process whose command line contains
	/// `Air` or `daemon`, using `ps` on Unix and `tasklist` on Windows.
	///
	/// A failed command or a failed spawn returns `false`.
	pub fn ValidateProcess(pid:u32) -> bool {
		#[cfg(unix)]
		{
			use std::process::Command;

			let output =
				Command::new("ps").arg("-p").arg(pid.to_string()).output();

			match output {
				Ok(output) => {
					if output.status.success() {
						let stdout = String::from_utf8_lossy(&output.stdout);

						// Validate it's actually an Air daemon process
						stdout.lines().skip(1).any(|line| {
							line.contains("Air") || line.contains("daemon")
						})
					} else {
						false
					}
				},

				Err(e) => {
					dev_log!(
						"daemon",
						"error: [Daemon] Failed to check process status: {}",
						e
					);

					false
				},
			}
		}

		#[cfg(windows)]
		{
			use std::process::Command;

			let output = Command::new("tasklist")
				.arg("/FI")
				.arg(format!("PID eq {}", pid))
				.arg("/FO")
				.arg("CSV")
				.output();

			match output {
				Ok(output) => {
					if output.status.success() {
						let stdout = String::from_utf8_lossy(&output.stdout);

						stdout.lines().any(|line| {
							line.contains(&pid.to_string())
								&& (line.contains("Air")
									|| line.contains("daemon"))
						})
					} else {
						false
					}
				},

				Err(e) => {
					dev_log!(
						"daemon",
						"error: [Daemon] Failed to check process status: {}",
						e
					);

					false
				},
			}
		}
	}
}
