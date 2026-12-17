//! # Air::Updates::PackageFormat: platform-native package formats
//!
//! ## What this is
//!
//! The enum of update delivery formats: `WindowsExe`, `MacOSDmg`,
//! `LinuxAppImage`, `LinuxDeb`, `LinuxRpm`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; the updater owns format
//!   selection.

/// Supported package formats by platform
#[derive(Debug, Clone, Copy)]
pub(super) enum PackageFormat {
	WindowsExe,

	MacOSDmg,

	LinuxAppImage,

	LinuxDeb,

	LinuxRpm,
}
