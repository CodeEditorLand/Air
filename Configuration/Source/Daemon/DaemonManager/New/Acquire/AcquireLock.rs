//! # LibraryAir::Daemon::DaemonManager::New::Acquire::AcquireLock: take the PID lock and single-instance slot, refusing when shutdown was requested or `IsAlreadyRunning`; then write the PID file, its checksum and set `IsRunning`

impl DaemonDaemonManager {
	/// Take the PID lock and the single-instance slot: refuse when shutdown
	/// was requested or `IsAlreadyRunning` is true, then write the PID file
	/// through a `.tmp` sibling (directory `0o700`, file `0o600` on Unix),
	/// record its checksum and set `IsRunning`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the lock is not acquired within 30 s,
	/// `ServiceUnavailable` when shutdown was requested or the daemon is
	/// already running, and `FileSystem` when the directory, temp file,
	/// rename or permissions step fails.
	pub async fn AcquireLock(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Acquiring daemon lock...");

		// One guard held for the rest of the method: locking the same mutex
		// again inside the guarded region would deadlock.
		let _lock = match tokio::time::timeout(
			Duration::from_secs(30),
			self.PIDLock.lock(),
		)
		.await
		{
			Ok(Guard) => Guard,

			Err(_) => {
				return Err(AirError::Internal(
					"Timeout acquiring PID lock".to_string(),
				));
			},
		};

		// Check if shutdown has been requested
		if self.ShutdownRequested.load(Ordering::Acquire) {
			return Err(AirError::ServiceUnavailable(
				"Shutdown requested, cannot acquire lock".to_string(),
			));
		}

		// Check if PID file exists and process is running with validation
		if self.IsAlreadyRunning().await? {
			return Err(AirError::ServiceUnavailable(
				"Air daemon is already running".to_string(),
			));
		}

		// Create PID directory with secure permissions if it doesn't exist
		// Append the suffix to the OS string instead of round-tripping
		// through `Path::display()`, which would lossily rewrite a non-UTF-8
		// PID path.
		let mut TempName = self.PIDFilePath.as_os_str().to_owned();

		TempName.push(".tmp");

		let TempDir = PathBuf::from(TempName);

		match self.PIDFilePath.parent() {
			Some(parent) => {
				fs::create_dir_all(parent).map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to create PID directory: {}",
						e
					))
				})?;

				// Set secure permissions on directory (user only)
				#[cfg(unix)]
				{
					fs::set_permissions(
						parent,
						fs::Permissions::from_mode(0o700),
					)
					.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to set directory permissions: {}",
							e
						))
					})?;

					use std::os::unix::fs::PermissionsExt;
				}
			},

			None => {},
		}

		// Generate PID content with checksum for validation
		let pid = std::process::id();

		let PIDContent = format!("{}|{}", pid, Hosted::Time::Now_Seconds::Fn());

		// Calculate checksum for integrity verification through the shared
		// digest owner.
		let checksum = Hosted::Digest::Bytes::Fn(PIDContent.as_bytes());

		// Write to temporary file first (atomic operation)
		let TempFileContent = format!("{}|CHECKSUM:{}", PIDContent, checksum);

		fs::write(&TempDir, &TempFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary PID file: {}",
				e
			))
		})?;

		// Atomic rename to avoid partial writes
		#[cfg(unix)]
		fs::rename(&TempDir, &self.PIDFilePath).map_err(|e| {
			// Rollback: clean up temp file on failure
			let _ = fs::remove_file(&TempDir);

			AirError::FileSystem(format!("Failed to rename PID file: {}", e))
		})?;

		#[cfg(not(unix))]
		fs::rename(&TempDir, &self.PIDFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempDir);

			AirError::FileSystem(format!("Failed to rename PID file: {}", e))
		})?;

		// Store checksum for later validation
		*self.PIDChecksum.lock().await = Some(checksum);

		// Set running state
		self.IsRunning.store(true, Ordering::Release);

		// Set secure permissions on PID file
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;

			match fs::set_permissions(
				&self.PIDFilePath,
				fs::Permissions::from_mode(0o600),
			) {
				Err(e) => {
					dev_log!(
						"daemon",
						"warn: [Daemon] Failed to set PID file permissions: {}",
						e
					);
				},

				Ok(_) => {},
			}
		}

		dev_log!("daemon", "[Daemon] Daemon lock acquired (PID: {})", pid);

		Ok(())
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
