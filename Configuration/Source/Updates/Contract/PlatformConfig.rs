//! # LibraryAir::Updates::Contract::PlatformConfig: platform-specific update configuration
//!
//! ## Contract
//!
//! - `PlatformConfig`: record of `platform`, `arch` and `package_format`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain data struct; `UpdateManager` chooses the
//!   package format and owns the value.

/// Platform-specific update configuration.
#[derive(Debug, Clone)]
pub(in crate::Updates) struct PlatformConfig {

	/// Operating system name (`windows`, `macos`, `linux` or `unknown`).
	pub(in crate::Updates) platform:String,

	/// CPU architecture (`x64`, `arm64`, `ia32` or `unknown`).
	pub(in crate::Updates) arch:String,

	/// Package format preferred on this platform.
	pub(in crate::Updates) package_format:PackageFormat,
}

use crate::Updates::Contract::PackageFormat::PackageFormat;
