//! # Daemon::PlatformInfo: the platform-specific daemon facts
//!
//! ## Contract
//!
//! - `Struct { Platform, ServiceName, RunAsUser }`: the platform, the system
//!   service name and the optional run-as user.
//!
//! ## Limits
//!
//! - Validates nothing; `DaemonManager::DetectPlatformInfo` sets `Platform`
//!   from `cfg!(target_os)`, `ServiceName` to `Air-daemon` and `RunAsUser` from
//!   the `USER` or `USERNAME` environment variable.

/// Platform-specific daemon information.
#[derive(Debug)]
pub struct DaemonPlatformInfo {
	/// Platform the daemon runs on.
	pub Platform: Platform,

	/// Service name used for system integration.
	pub ServiceName: String,

	/// User the daemon runs as, when `USER` or `USERNAME` is set.
	pub RunAsUser: Option<String>,
}

use crate::Daemon::Platform::DaemonPlatformEnum as Platform;
