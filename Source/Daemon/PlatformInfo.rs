//! # Daemon::PlatformInfo: the platform-specific daemon facts
//!
//! ## What this is
//!
//! The platform, the service name used for system integration, and the user the
//! daemon runs as.
//!
//! ## What it refuses
//!
//! - A generic service name: the name is part of the record, so installing the
//!   daemon cannot fall back to a label the system will not recognise.

use crate::Daemon::Platform::Platform;

/// Platform-specific daemon information
#[derive(Debug)]
pub struct PlatformInfo {
	/// Platform type
	pub Platform:Platform,

	/// Service name for system integration
	pub ServiceName:String,

	/// User under which daemon runs
	pub RunAsUser:Option<String>,
}
