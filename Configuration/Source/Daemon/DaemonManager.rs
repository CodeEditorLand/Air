//! # LibraryAir::Daemon::DaemonManager: daemon lifecycle
//!
//! ## Contract
//!
//! - `DaemonManager::New(<PIDFilePath>) -> Result<Self>`: manager for
//!   `<PIDFilePath>` or the platform default, with platform info detected.
//! - `AcquireLock(&self) -> Result<()>`: refuses when a shutdown was requested
//!   or a PID file names a live Air process; otherwise writes
//!   `<pid>|<timestamp>|CHECKSUM:<sha256>` to a `.tmp` sibling, renames it to
//!   the PID file and sets `IsRunning`.
//! - `IsAlreadyRunning(&self) -> Result<bool>`: reads the PID file, treats a
//!   malformed file as stale, cleans a stale file and reports whether the PID
//!   names a live Air process.
//! - `ReleaseLock(&self) -> Result<()>`: clears `IsRunning` and the checksum,
//!   then removes the PID file and any `.tmp` sibling.
//! - `GetStatus(&self) -> Result<DaemonStatus>`: snapshot of the running flag,
//!   PID file existence, PID, platform, service name and shutdown flag.
//! - `GenerateServiceFile`/`InstallService`/`UninstallService`: systemd unit,
//!   launchd plist or Windows XML configuration for `Air-daemon`.
//! - `MUST NOT` start a second instance when the PID file names a live Air
//!   process (mechanism: the `IsAlreadyRunning` check in `AcquireLock`,
//!   returning `ServiceUnavailable`).
//!
//! ## Limits
//!
//! - The duplicate check is not an OS-level lock: two processes starting at the
//!   same moment can both pass it. The PID file's checksum is never compared
//!   because the parser looks for `CHECKSUM:` in `parts[1]` while the file
//!   stores it in `parts[2]`.
//! - Process liveness is decided by `ps`/`tasklist` output containing `Air` or
//!   `daemon`; a reused PID running another program reads as not running.
//! - Service installation writes the file and, on systemd, runs `systemctl
//!   daemon-reload`; it does not enable, start or register the service. The
//!   launchd and Windows paths only write the file.
//! - No Mountain coordination and no state persistence across restarts live
//!   here: `RequestShutdown` and `ClearShutdownRequest` only set a flag, and
//!   `New` never fails.
//! - On non-Windows targets the three service methods return
//!   `ServiceUnavailable` for `Platform::Windows`.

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

pub mod New;

pub mod Cleanup;

pub mod Generate;

pub mod Install;

/// Daemon lifecycle manager: PID file, service files and shutdown flag.
#[derive(Debug)]
pub struct Struct {
	/// PID file path
	PIDFilePath:PathBuf,

	/// Whether daemon is running
	IsRunning:Arc<AtomicBool>,

	/// Platform-specific daemon info
	PlatformInfo:PlatformInfo,

	/// Lock for atomic PID file operations (prevents race conditions)
	PidLock:Arc<Mutex<()>>,

	/// Checksum for PID file integrity verification
	PIDChecksum:Arc<Mutex<Option<String>>>,

	/// Graceful shutdown flag
	ShutdownRequested:Arc<AtomicBool>,
}
