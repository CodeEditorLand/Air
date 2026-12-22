//! # LibraryAir::Updates::PlatformConfig: platform-specific update configuration
//!
//! ## Contract
//!
//! - `PlatformConfig`: record of `platform`, `arch` and `package_format`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain data struct; `UpdateManager` chooses the
//!   package format and owns the value.

use super::PackageFormat::PackageFormat;

/// Platform-specific update configuration.
#[derive(Debug, Clone)]
pub(super) struct PlatformConfig {

	/// Operating system name (`windows`, `macos`, `linux` or `unknown`).
	pub(super) platform:String,

	/// CPU architecture (`x64`, `arm64`, `ia32` or `unknown`).
	pub(super) arch:String,

	/// Package format preferred on this platform.
	pub(super) package_format:PackageFormat,
}
