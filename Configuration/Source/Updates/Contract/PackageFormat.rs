//! # LibraryAir::Updates::Contract::PackageFormat: platform-native package formats
//!
//! ## Contract
//!
//! - `PackageFormat`: enum of update delivery formats: `WindowsExe`,
//!   `MacOSDmg`, `LinuxAppImage`, `LinuxDeb`, `LinuxRpm`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain enum only; `UpdateManager` owns format
//!   selection.

/// Supported package formats by platform.
#[derive(Debug, Clone, Copy)]
pub(in crate::Updates) enum PackageFormat {

	/// Windows `.exe` installer.
	WindowsExe,

	/// macOS `.dmg` disk image.
	MacOSDmg,

	/// Linux AppImage bundle.
	LinuxAppImage,

	/// Debian `.deb` package.
	LinuxDeb,

	/// RPM package.
	LinuxRpm,
}
