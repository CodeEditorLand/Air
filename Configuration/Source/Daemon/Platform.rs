//! # Daemon::Platform: which platform the daemon is on
//!
//! ## Contract
//!
//! - `Enum { Linux, MacOS, Windows, Unknown }`: the four platforms the daemon
//!   recognises.
//! - `MUST NOT` guess an unrecognised platform: `Unknown` is its own variant
//!   (mechanism: enum type).
//!
//! ## Limits
//!
//! - Carries no detection; `DaemonManager::DetectPlatform` maps
//!   `cfg!(target_os)` onto the variants.

/// Platform the daemon is running on.
#[derive(Debug, Clone, PartialEq)]
pub enum DaemonPlatformEnum {

	/// Linux.
	Linux,

	/// macOS.
	MacOS,

	/// Windows.
	Windows,

	/// A target none of the recognised platforms matches.
	Unknown,
}
