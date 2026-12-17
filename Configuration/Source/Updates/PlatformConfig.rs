//! # Air::Updates::PlatformConfig: platform-specific update configuration
//!
//! ## What this is
//!
//! The current platform, architecture and preferred package format for update
//! delivery.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; the updater owns
//!   choosing the package format.

use super::PackageFormat::PackageFormat;

/// Platform-specific update configuration
#[derive(Debug, Clone)]
pub(super) struct PlatformConfig {
	pub(super) platform:String,

	pub(super) arch:String,

	pub(super) package_format:PackageFormat,
}
